//! The size budgets of the release: the executable, the installer and the WebAssembly module of the window stay
//! under a fixed size. `cargo xtask budgets` measures them after `cargo tauri build`.

use std::path::{Path, PathBuf};

/// One mebibyte
pub const MIB: u64 = 1_048_576;
/// The budget of `vitals.exe`
pub const EXE_BUDGET: u64 = 9 * MIB;
/// The budget of the NSIS installer
pub const INSTALLER_BUDGET: u64 = 4 * MIB;
/// The budget of the `.wasm` of the window
pub const WASM_BUDGET: u64 = 2 * MIB;

/// One artifact of the release against its budget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Measured {
    /// The artifact, as the finding names it
    pub what: &'static str,
    /// The size in bytes, `None` when the artifact does not exist
    pub bytes: Option<u64>,
    /// The most the artifact may take, in bytes
    pub budget: u64,
}

/// The artifacts that are missing or over their budget, one finding each.
#[must_use]
pub fn problems(measured: &[Measured]) -> Vec<String> {
    let mut found = Vec::new();
    for &Measured {
        what,
        bytes,
        budget,
    } in measured
    {
        match bytes {
            None => found.push(format!(
                "{what} is missing: run `cargo tauri build` before `cargo xtask budgets`"
            )),
            Some(size) if size > budget => found.push(format!(
                "{what} is {size} bytes, over its budget of {budget} bytes"
            )),
            Some(_) => {}
        }
    }
    found
}

/// The file name of the NSIS installer that Tauri builds for a product and a version.
#[must_use]
pub fn installer_file(product: &str, version: &str) -> String {
    format!("{product}_{version}_x64-setup.exe")
}

/// The Cargo target folder: `CARGO_TARGET_DIR` (joined to the repository root when relative) or `<root>/target`.
#[must_use]
pub fn target_dir(root: &Path, configured: Option<&str>) -> PathBuf {
    match configured {
        None => root.join("target"),
        Some(dir) => {
            let dir = Path::new(dir);
            if dir.is_absolute() {
                dir.to_path_buf()
            } else {
                root.join(dir)
            }
        }
    }
}

/// The one `.wasm` among the file names of the `dist` folder.
///
/// # Errors
///
/// There is no `.wasm` file, or more than one.
pub fn pick_wasm(names: &[String]) -> Result<String, String> {
    let wasm: Vec<&String> = names
        .iter()
        .filter(|name| {
            Path::new(name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("wasm"))
        })
        .collect();
    match wasm.as_slice() {
        [one] => Ok((*one).clone()),
        [] => Err("no .wasm file in the dist folder: build the window first".to_owned()),
        many => Err(format!(
            "{} .wasm files in the dist folder, expected one",
            many.len()
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXE: u64 = 9_437_184;
    const INSTALLER: u64 = 4_194_304;
    const WASM: u64 = 2_097_152;

    fn measured(exe: Option<u64>, installer: Option<u64>, wasm: Option<u64>) -> Vec<Measured> {
        vec![
            Measured {
                what: "vitals.exe",
                bytes: exe,
                budget: EXE_BUDGET,
            },
            Measured {
                what: "installer",
                bytes: installer,
                budget: INSTALLER_BUDGET,
            },
            Measured {
                what: "wasm",
                bytes: wasm,
                budget: WASM_BUDGET,
            },
        ]
    }

    /// One finding that names the artifact and both numbers
    fn assert_one_naming(found: &[String], what: &str, bytes: u64, budget: u64) {
        assert_eq!(found.len(), 1, "one finding: {found:?}");
        for text in [what.to_owned(), bytes.to_string(), budget.to_string()] {
            assert!(found[0].contains(&text), "{text} in {found:?}");
        }
    }

    #[test]
    fn the_constants_are_the_budgets() {
        assert_eq!(MIB, 1_048_576);
        assert_eq!(EXE_BUDGET, EXE);
        assert_eq!(INSTALLER_BUDGET, INSTALLER);
        assert_eq!(WASM_BUDGET, WASM);
    }

    #[test]
    fn sizes_at_the_budgets_give_no_finding() {
        let found = problems(&measured(Some(EXE), Some(INSTALLER), Some(WASM)));
        assert_eq!(found, Vec::<String>::new());
    }

    #[test]
    fn the_baseline_gives_no_finding() {
        let found = problems(&measured(Some(8_248_320), Some(3_529_789), Some(1_872_326)));
        assert_eq!(found, Vec::<String>::new());
    }

    #[test]
    fn an_executable_over_the_budget_is_named() {
        let found = problems(&measured(Some(EXE + 1), Some(INSTALLER), Some(WASM)));
        assert_one_naming(&found, "vitals.exe", EXE + 1, EXE);
    }

    #[test]
    fn an_installer_over_the_budget_is_named() {
        let found = problems(&measured(Some(EXE), Some(INSTALLER + 1), Some(WASM)));
        assert_one_naming(&found, "installer", INSTALLER + 1, INSTALLER);
    }

    #[test]
    fn a_wasm_over_the_budget_is_named() {
        let found = problems(&measured(Some(EXE), Some(INSTALLER), Some(WASM + 1)));
        assert_one_naming(&found, "wasm", WASM + 1, WASM);
    }

    #[test]
    fn a_missing_artifact_names_itself_and_says_to_build() {
        let found = problems(&measured(Some(EXE), None, Some(WASM)));
        assert_eq!(found.len(), 1, "one finding: {found:?}");
        assert!(found[0].contains("installer"), "{found:?}");
        assert!(found[0].contains("cargo tauri build"), "{found:?}");
    }

    #[test]
    fn the_installer_file_follows_the_tauri_name() {
        assert_eq!(
            installer_file("Vitals", "0.1.0"),
            "Vitals_0.1.0_x64-setup.exe"
        );
    }

    #[test]
    fn the_target_dir_defaults_to_target_in_the_root() {
        let root = Path::new("repo");
        assert_eq!(target_dir(root, None), root.join("target"));
    }

    #[test]
    fn an_absolute_target_dir_stays() {
        let root = Path::new("repo");
        let absolute = std::env::temp_dir().join("tgt");
        let configured = absolute.to_string_lossy();
        assert_eq!(target_dir(root, Some(&configured)), absolute);
    }

    #[test]
    fn a_relative_target_dir_joins_the_root() {
        let root = Path::new("repo");
        assert_eq!(target_dir(root, Some("tgt")), root.join("tgt"));
    }

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn the_one_wasm_is_picked() {
        let list = names(&[
            "index.html",
            "vitals-ui-abc.js",
            "vitals-ui-abc_bg.wasm",
            "app.css",
        ]);
        assert_eq!(pick_wasm(&list), Ok("vitals-ui-abc_bg.wasm".to_owned()));
    }

    #[test]
    fn no_wasm_is_an_error() {
        assert!(pick_wasm(&names(&["a.js", "b.css"])).is_err());
    }

    #[test]
    fn two_wasm_files_are_an_error() {
        assert!(pick_wasm(&names(&["a.wasm", "b.wasm", "c.js"])).is_err());
    }
}
