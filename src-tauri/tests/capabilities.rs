//! Pins the permissions of the main window: exactly what the own title bar needs.

use std::collections::BTreeSet;
use std::error::Error;
use std::path::PathBuf;

use serde_json::Value;

type TestResult = Result<(), Box<dyn Error>>;

fn capability() -> Result<Value, Box<dyn Error>> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("capabilities/default.json");
    let text = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&text)?)
}

fn strings<'a>(capability: &'a Value, key: &str) -> Result<Vec<&'a str>, Box<dyn Error>> {
    capability
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{key} is an array"))?
        .iter()
        .map(|item| {
            item.as_str()
                .ok_or_else(|| format!("an entry of {key} is a plain string").into())
        })
        .collect()
}

#[test]
fn the_capability_targets_only_the_main_window() -> TestResult {
    let capability = capability()?;
    assert_eq!(strings(&capability, "windows")?, ["main"]);
    Ok(())
}

#[test]
fn the_window_grants_exactly_the_title_bar_permissions() -> TestResult {
    let capability = capability()?;
    let permissions = strings(&capability, "permissions")?;
    let granted: BTreeSet<&str> = permissions.iter().copied().collect();
    let expected: BTreeSet<&str> = [
        "core:default",
        "core:window:allow-minimize",
        "core:window:allow-toggle-maximize",
        "core:window:allow-close",
        "core:window:allow-start-dragging",
    ]
    .into_iter()
    .collect();
    assert_eq!(
        permissions.len(),
        expected.len(),
        "no permission is listed twice"
    );
    assert_eq!(granted, expected);
    Ok(())
}
