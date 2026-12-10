//! The permission check of `cargo xtask check`: the commands of the contract, the handler of the shell and the
//! capability of the window name the same set, and the build script registers the contract.

/// The text of the three files the check reads.
#[derive(Debug, Clone, Copy)]
pub struct Sources<'a> {
    /// `src-tauri/src/lib.rs`, with the `generate_handler!` list
    pub handler: &'a str,
    /// `src-tauri/build.rs`, which registers `vitals_ipc::command::ALL`
    pub build_script: &'a str,
    /// `src-tauri/capabilities/default.json`
    pub capability: &'a str,
}

/// The function names listed in `generate_handler![...]`: the last `::` segment of each entry.
fn handler_names(handler: &str) -> Result<Vec<&str>, String> {
    const OPEN: &str = "generate_handler![";
    let start = handler
        .find(OPEN)
        .ok_or_else(|| "src-tauri/src/lib.rs has no generate_handler! list".to_owned())?
        + OPEN.len();
    let list = &handler[start..];
    let end = list
        .find(']')
        .ok_or_else(|| "the generate_handler! list is not closed".to_owned())?;
    Ok(list[..end]
        .split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(|entry| entry.rsplit("::").next().unwrap_or(entry))
        .collect())
}

/// The colon-less entries of `permissions` in the capability: a string, or an object's `identifier`.
fn app_permissions(capability: &str) -> Result<Vec<String>, String> {
    let value: serde_json::Value = serde_json::from_str(capability)
        .map_err(|error| format!("the capability is not JSON: {error}"))?;
    let entries = value
        .get("permissions")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| "the capability has no permissions list".to_owned())?;
    Ok(entries
        .iter()
        .filter_map(|entry| {
            entry
                .as_str()
                .or_else(|| entry.get("identifier").and_then(serde_json::Value::as_str))
        })
        .filter(|identifier| !identifier.contains(':'))
        .map(str::to_owned)
        .collect())
}

/// What is out of step between the contract, the handler, the build script and the capability.
///
/// # Errors
///
/// The capability is not JSON, or the handler text has no `generate_handler!` list.
pub fn problems(contract: &[&str], sources: &Sources<'_>) -> Result<Vec<String>, String> {
    let Sources {
        handler,
        build_script,
        capability,
    } = sources;
    let handled = handler_names(handler)?;
    let granted = app_permissions(capability)?;
    let mut findings = Vec::new();
    if !build_script.contains("command::ALL") {
        findings.push(
            "src-tauri/build.rs does not register vitals_ipc::command::ALL: Tauri would not know the permissions"
                .to_owned(),
        );
    }
    for (index, name) in handled.iter().enumerate() {
        if handled[..index].contains(name) {
            findings.push(format!("generate_handler! lists `{name}` twice"));
        } else if !contract.contains(name) {
            findings.push(format!(
                "generate_handler! lists `{name}`, which is not in vitals_ipc::command::ALL"
            ));
        }
    }
    let mut expected = Vec::new();
    for name in contract {
        if !handled.contains(name) {
            findings.push(format!(
                "`{name}` is in vitals_ipc::command::ALL but not in generate_handler!"
            ));
        }
        let permission = format!("allow-{}", name.replace('_', "-"));
        if !granted.contains(&permission) {
            findings.push(format!(
                "capabilities/default.json does not grant `{permission}` for the command `{name}`"
            ));
        }
        expected.push(permission);
    }
    for permission in &granted {
        if !expected.contains(permission) {
            findings.push(format!(
                "capabilities/default.json grants `{permission}`, which is no command's allow permission"
            ));
        }
    }
    Ok(findings)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONTRACT: [&str; 2] = ["a_b", "c"];
    const HANDLER: &str = "tauri::generate_handler![commands::a_b, commands::disks::c]";
    const BUILD: &str = "tauri_build::Attributes::new().app_manifest(tauri_build::AppManifest::new().commands(vitals_ipc::command::ALL))";
    const CAPABILITY: &str = r#"{"permissions": ["core:default", "allow-a-b", "allow-c"]}"#;

    fn run(handler: &str, build_script: &str, capability: &str) -> Result<Vec<String>, String> {
        problems(
            &CONTRACT,
            &Sources {
                handler,
                build_script,
                capability,
            },
        )
    }

    /// The findings of the given sources, which must be Ok
    fn findings(handler: &str, build_script: &str, capability: &str) -> Vec<String> {
        run(handler, build_script, capability).unwrap_or_else(|error| vec![format!("Err: {error}")])
    }

    /// One finding that names every one of `names`
    fn assert_one_naming(found: &[String], names: &[&str]) {
        assert_eq!(found.len(), 1, "one finding: {found:?}");
        for name in names {
            assert!(found[0].contains(name), "{name} in {found:?}");
        }
    }

    #[test]
    fn matching_lists_give_no_finding() {
        assert_eq!(findings(HANDLER, BUILD, CAPABILITY), Vec::<String>::new());
    }

    #[test]
    fn a_capability_entry_as_an_object_counts() {
        let capability =
            r#"{"permissions": ["core:default", "allow-a-b", {"identifier": "allow-c"}]}"#;
        assert_eq!(findings(HANDLER, BUILD, capability), Vec::<String>::new());
    }

    #[test]
    fn a_handler_beyond_the_contract_is_named() {
        let handler = "generate_handler![commands::a_b, commands::disks::c, commands::d]";
        assert_one_naming(&findings(handler, BUILD, CAPABILITY), &["d"]);
    }

    #[test]
    fn a_contract_command_missing_from_the_handler_is_named() {
        let handler = "generate_handler![commands::a_b]";
        assert_one_naming(&findings(handler, BUILD, CAPABILITY), &["c"]);
    }

    #[test]
    fn a_handler_that_lists_a_command_twice_names_it() {
        let handler = "generate_handler![commands::a_b, commands::c, commands::disks::c]";
        assert_one_naming(&findings(handler, BUILD, CAPABILITY), &["c"]);
    }

    #[test]
    fn a_command_without_its_permission_is_named() {
        let capability = r#"{"permissions": ["core:default", "allow-a-b"]}"#;
        assert_one_naming(&findings(HANDLER, BUILD, capability), &["c", "allow-c"]);
    }

    #[test]
    fn a_permission_of_no_command_is_named() {
        let capability = r#"{"permissions": ["core:default", "allow-a-b", "allow-c", "allow-x"]}"#;
        assert_one_naming(&findings(HANDLER, BUILD, capability), &["allow-x"]);
    }

    #[test]
    fn a_deny_permission_is_named() {
        let capability = r#"{"permissions": ["core:default", "allow-a-b", "allow-c", "deny-c"]}"#;
        assert_one_naming(&findings(HANDLER, BUILD, capability), &["deny-c"]);
    }

    #[test]
    fn a_build_script_without_the_contract_is_named() {
        let build = "tauri_build::build();";
        assert_one_naming(
            &findings(HANDLER, build, CAPABILITY),
            &["src-tauri/build.rs"],
        );
    }

    #[test]
    fn a_capability_that_is_not_json_is_an_error() {
        assert!(run(HANDLER, BUILD, "not json").is_err());
    }

    #[test]
    fn a_handler_without_the_macro_is_an_error() {
        assert!(run("fn main() {}", BUILD, CAPABILITY).is_err());
    }
}
