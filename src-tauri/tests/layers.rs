//! Pins the layers of the core crates: which crate may depend on which, where `unsafe` and started processes live.
//!
//! The manifests are read as text (the keys of every dependencies table, target tables included), so a dependency
//! added to the wrong crate fails here before it fails in a review.

use std::collections::BTreeSet;
use std::error::Error;
use std::path::{Path, PathBuf};

type TestResult = Result<(), Box<dyn Error>>;

const DEPENDENCY_TABLES: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];

const CORE_FORBIDS: [&str; 6] = [
    "windows",
    "wmi",
    "rusqlite",
    "tauri",
    "vitals-win",
    "vitals-store",
];
const STORE_FORBIDS: [&str; 4] = ["windows", "wmi", "tauri", "vitals-win"];
const WIN_FORBIDS: [&str; 3] = ["rusqlite", "tauri", "vitals-store"];

const FORBIDDEN_SOURCE: [&str; 4] = [
    "std::os::windows",
    "Command::new",
    "windows::Win32",
    "wmi::",
];

const APP_FORBIDS: [&str; 3] = ["windows", "wmi", "rusqlite"];

fn crate_dir(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("crates")
        .join(name)
}

fn app_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn manifest_of(dir: &Path) -> Result<BTreeSet<String>, Box<dyn Error>> {
    let manifest = std::fs::read_to_string(dir.join("Cargo.toml"))?;
    Ok(dependency_names(&manifest))
}

/// The key a dependencies table entry names, whatever its form (`name = ...`, `name.workspace = ...`).
fn entry_key(line: &str) -> Option<&str> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    let before_value = line.split('=').next()?.trim();
    let key = before_value
        .split('.')
        .next()?
        .trim()
        .trim_matches(['"', '\'']);
    (!key.is_empty()).then_some(key)
}

/// The dependency a table header introduces itself (`[dependencies.name]`), if it does.
fn header_key(header: &str) -> Option<&str> {
    DEPENDENCY_TABLES.iter().find_map(|table| {
        let at = header.find(&format!("{table}."))?;
        let starts_a_segment = at == 0 || header[..at].ends_with('.');
        starts_a_segment.then(|| header[at + table.len() + 1..].trim_matches(['"', '\'']))
    })
}

fn is_dependency_table(header: &str) -> bool {
    DEPENDENCY_TABLES
        .iter()
        .any(|table| header == *table || header.ends_with(&format!(".{table}")))
}

fn dependency_names(manifest: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut in_table = false;
    for line in manifest.lines() {
        let trimmed = line.trim();
        if let Some(header) = trimmed
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            let header = header.trim_matches(['[', ']']).trim();
            in_table = is_dependency_table(header);
            if let Some(key) = header_key(header) {
                names.insert(key.to_owned());
            }
        } else if in_table && let Some(key) = entry_key(trimmed) {
            names.insert(key.to_owned());
        }
    }
    names
}

fn dependencies_of(name: &str) -> Result<BTreeSet<String>, Box<dyn Error>> {
    manifest_of(&crate_dir(name))
}

fn assert_forbids(name: &str, forbidden: &[&str]) -> TestResult {
    let dependencies = dependencies_of(name)?;
    for dependency in forbidden {
        assert!(
            !dependencies.contains(*dependency),
            "{name} must not depend on {dependency}"
        );
    }
    Ok(())
}

fn rust_files(dir: &Path, found: &mut Vec<PathBuf>) -> TestResult {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            rust_files(&path, found)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
    Ok(())
}

fn assert_source_is_clean(name: &str) -> TestResult {
    assert_dir_is_clean(name, &crate_dir(name))
}

fn assert_dir_is_clean(name: &str, dir: &Path) -> TestResult {
    let mut files = Vec::new();
    rust_files(&dir.join("src"), &mut files)?;
    assert!(!files.is_empty(), "{name} has a lib.rs");
    for file in files {
        let text = std::fs::read_to_string(&file)?;
        for needle in FORBIDDEN_SOURCE {
            assert!(
                !text.contains(needle),
                "{} must not contain {needle}",
                file.display()
            );
        }
    }
    Ok(())
}

fn assert_forbids_unsafe(name: &str) -> TestResult {
    assert_dir_forbids_unsafe(name, &crate_dir(name))
}

fn assert_dir_forbids_unsafe(name: &str, dir: &Path) -> TestResult {
    let lib = std::fs::read_to_string(dir.join("src").join("lib.rs"))?;
    assert!(
        lib.contains("#![forbid(unsafe_code)]"),
        "the lib.rs of {name} forbids unsafe_code"
    );
    Ok(())
}

#[test]
fn the_parser_reads_every_form_of_a_dependency() {
    let manifest = r#"
[package]
name = "sample"

[dependencies]
plain = "1"
shared.workspace = true
"quoted" = { version = "2" }
# commented = "3"

[dependencies.spelled_out]
version = "4"

[target.'cfg(windows)'.dependencies]
windows = "0.62"

[target.'cfg(windows)'.dependencies.wmi]
version = "0.17"

[dev-dependencies]
tempfile = "3"

[lints]
workspace = true
"#;
    let names = dependency_names(manifest);
    let expected: BTreeSet<String> = [
        "plain",
        "shared",
        "quoted",
        "spelled_out",
        "windows",
        "wmi",
        "tempfile",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert_eq!(names, expected);
}

#[test]
fn core_depends_on_no_windows_database_or_window_crate() -> TestResult {
    assert_forbids("vitals-core", &CORE_FORBIDS)
}

#[test]
fn store_depends_on_no_windows_or_window_crate() -> TestResult {
    assert_forbids("vitals-store", &STORE_FORBIDS)
}

#[test]
fn win_depends_on_no_database_or_window_crate() -> TestResult {
    assert_forbids("vitals-win", &WIN_FORBIDS)
}

#[test]
fn core_and_store_forbid_unsafe_code() -> TestResult {
    assert_forbids_unsafe("vitals-core")?;
    assert_forbids_unsafe("vitals-store")
}

#[test]
fn core_and_store_sources_name_no_windows_api_or_process() -> TestResult {
    assert_source_is_clean("vitals-core")?;
    assert_source_is_clean("vitals-store")
}

#[test]
fn the_app_depends_on_no_windows_or_database_crate() -> TestResult {
    let dependencies = manifest_of(&app_dir())?;
    for dependency in APP_FORBIDS {
        assert!(
            !dependencies.contains(dependency),
            "vitals must not depend on {dependency}"
        );
    }
    Ok(())
}

#[test]
fn the_app_forbids_unsafe_code() -> TestResult {
    assert_dir_forbids_unsafe("vitals", &app_dir())
}

#[test]
fn the_app_source_names_no_windows_api_or_process() -> TestResult {
    assert_dir_is_clean("vitals", &app_dir())
}

#[test]
fn windows_crates_live_only_in_the_win_manifest_and_sqlite_in_the_store_manifest() -> TestResult {
    let crates = std::fs::read_dir(app_dir().join("..").join("crates"))?;
    let mut manifests = vec![("vitals".to_owned(), app_dir())];
    for entry in crates {
        let path = entry?.path();
        if path.join("Cargo.toml").is_file() {
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            manifests.push((name, path));
        }
    }
    for (name, dir) in manifests {
        let dependencies = manifest_of(&dir)?;
        for dependency in ["windows", "wmi"] {
            assert!(
                name == "vitals-win" || !dependencies.contains(dependency),
                "{name} must not depend on {dependency}"
            );
        }
        assert!(
            name == "vitals-store" || !dependencies.contains("rusqlite"),
            "{name} must not depend on rusqlite"
        );
    }
    Ok(())
}
