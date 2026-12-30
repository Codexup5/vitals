//! `cargo xtask <task>`: the project tasks that are not a plain cargo command.
//!
//! - `styles` compiles the SCSS of the window into `crates/vitals-ui/assets/app.css` (Trunk runs it before a build)
//! - `tokens` builds `styles/_tokens.scss` from the DTCG data
//! - `check` fails on a stale `_tokens.scss`, a design rule or a style rule: the design gates of the kit, in Rust, and
//!   on a command that the contract, the handler, the build script and the capability of the window do not agree on
//! - `budgets` checks the size of the release executable, the installer and the WebAssembly module against their
//!   budgets, after `cargo tauri build`; it is not part of `check`
//! - `commits <range>` checks the commit headers of a range, `origin/main..HEAD` by default
//! - `header <text>` checks one header, the title of a pull request
//! - `oui <oui.csv>` rebuilds `crates/vitals-core/data/oui.tsv` from the IEEE registry of MAC prefixes

mod budgets;
mod commits;
mod oui;
mod permissions;
mod styles;
mod tokens;

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

fn root() -> PathBuf {
    root_of(std::env::var_os("CARGO_MANIFEST_DIR"))
}

// The folder cargo runs for, not the compiled-in one: checkouts that share a target folder share this executable too
fn root_of(manifest_dir: Option<OsString>) -> PathBuf {
    manifest_dir
        .map_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")), PathBuf::from)
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

fn ui() -> PathBuf {
    root().join("crates").join("vitals-ui")
}

fn report(findings: &[String]) -> ExitCode {
    for finding in findings {
        eprintln!("{finding}");
    }
    if findings.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn styles() -> Result<Vec<String>, String> {
    let css = styles::compile(&ui().join("styles").join("main.scss"))?;
    let assets = ui().join("assets");
    fs::write(assets.join("app.css"), css).map_err(|error| error.to_string())?;
    Ok(Vec::new())
}

fn tokens() -> Result<Vec<String>, String> {
    let built = tokens::build(&ui().join("tokens"))?;
    fs::write(ui().join("styles").join("_tokens.scss"), built)
        .map_err(|error| error.to_string())?;
    Ok(Vec::new())
}

fn check() -> Result<Vec<String>, String> {
    let mut findings = Vec::new();
    let built = tokens::build(&ui().join("tokens"))?;
    let current = fs::read_to_string(ui().join("styles").join("_tokens.scss")).unwrap_or_default();
    if current.replace("\r\n", "\n") != built {
        findings.push(
            "styles/_tokens.scss is stale: run `cargo xtask tokens` and commit the result"
                .to_owned(),
        );
    }
    findings.extend(tokens::check(&ui().join("tokens"))?);
    let styles_dir = ui().join("styles");
    let mut entries: Vec<PathBuf> = fs::read_dir(&styles_dir)
        .map_err(|error| error.to_string())?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "scss")
        })
        .filter(|path| path.file_name().is_some_and(|name| name != "_tokens.scss"))
        .collect();
    entries.sort();
    for path in entries {
        let allows_important = path.file_name().is_some_and(|name| name == "_base.scss");
        findings.extend(styles::lint(&path, allows_important)?);
    }
    // The stylesheet must compile, or the window ships without styles
    styles::compile(&styles_dir.join("main.scss"))?;
    findings.extend(command_permissions()?);
    Ok(findings)
}

fn command_permissions() -> Result<Vec<String>, String> {
    let shell = root().join("src-tauri");
    let read = |path: PathBuf| {
        fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))
    };
    let handler = read(shell.join("src").join("lib.rs"))?;
    let build_script = read(shell.join("build.rs"))?;
    let capability = read(shell.join("capabilities").join("default.json"))?;
    permissions::problems(
        vitals_ipc::command::ALL,
        &permissions::Sources {
            handler: &handler,
            build_script: &build_script,
            capability: &capability,
        },
    )
}

fn size_of(path: &Path) -> Option<u64> {
    fs::metadata(path).ok().map(|meta| meta.len())
}

fn budgets() -> Result<Vec<String>, String> {
    let shell = root().join("src-tauri");
    let path = shell.join("tauri.conf.json");
    let text = fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let config: serde_json::Value =
        serde_json::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))?;
    let field = |name: &str| {
        config
            .get(name)
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| format!("{} has no {name}", path.display()))
    };
    let installer = budgets::installer_file(field("productName")?, field("version")?);
    let configured = std::env::var("CARGO_TARGET_DIR").ok();
    let release = budgets::target_dir(&root(), configured.as_deref()).join("release");
    let dist = ui().join("dist");
    let names: Vec<String> = fs::read_dir(&dist)
        .map_err(|error| format!("{}: {error}", dist.display()))?
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    let wasm = budgets::pick_wasm(&names)?;
    let measured = [
        budgets::Measured {
            what: "vitals.exe",
            bytes: size_of(&release.join("vitals.exe")),
            budget: budgets::EXE_BUDGET,
        },
        budgets::Measured {
            what: "installer",
            bytes: size_of(&release.join("bundle").join("nsis").join(installer)),
            budget: budgets::INSTALLER_BUDGET,
        },
        budgets::Measured {
            what: "wasm",
            bytes: size_of(&dist.join(wasm)),
            budget: budgets::WASM_BUDGET,
        },
    ];
    for item in &measured {
        match item.bytes {
            Some(bytes) => eprintln!("{}: {bytes} of {} bytes", item.what, item.budget),
            None => eprintln!("{}: missing, budget {} bytes", item.what, item.budget),
        }
    }
    // `cargo tauri dev` and `trunk serve` leave a debug build in dist, which the release exe does not embed
    eprintln!(
        "the wasm is the last Trunk build in crates/vitals-ui/dist: run cargo tauri build first"
    );
    Ok(budgets::problems(&measured))
}

fn commit_headers(range: &str) -> Result<Vec<String>, String> {
    let output = Command::new("git")
        .args(["log", "--format=%s", range])
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|header| commits::problem(header).map(|problem| format!("{header}: {problem}")))
        .collect())
}

fn oui_data(csv: &str) -> Result<Vec<String>, String> {
    let text = fs::read_to_string(csv).map_err(|error| format!("{csv}: {error}"))?;
    let data = root().join("crates").join("vitals-core").join("data");
    fs::create_dir_all(&data).map_err(|error| error.to_string())?;
    fs::write(data.join("oui.tsv"), oui::compact(&text)).map_err(|error| error.to_string())?;
    Ok(Vec::new())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let outcome = match args.first().map(String::as_str) {
        Some("styles") => styles(),
        Some("tokens") => tokens(),
        Some("check") => check(),
        Some("budgets") => budgets(),
        Some("commits") => commit_headers(args.get(1).map_or("origin/main..HEAD", String::as_str)),
        Some("header") => {
            let header = args.get(1).map_or("", String::as_str);
            Ok(commits::problem(header)
                .map(|problem| format!("{header}: {problem}"))
                .into_iter()
                .collect())
        }
        Some("oui") => args
            .get(1)
            .map_or_else(|| Err("usage: cargo xtask oui <oui.csv>".to_owned()), |csv| oui_data(csv)),
        _ => Err(
            "usage: cargo xtask styles | tokens | check | budgets | commits [range] | header <text> | oui <oui.csv>"
                .to_owned(),
        ),
    };
    match outcome {
        Ok(findings) => report(&findings),
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_root_is_of_the_checkout_that_cargo_runs() {
        let other = Path::new("other-checkout");
        let manifest_dir = other.join("xtask").into_os_string();
        assert_eq!(root_of(Some(manifest_dir)), other);
    }

    #[test]
    fn without_cargo_the_root_is_the_compiled_one() {
        let compiled = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        assert_eq!(root_of(None), compiled);
    }
}
