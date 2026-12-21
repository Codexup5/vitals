//! Pins the permissions of the main window: the own title bar and one permission for every command.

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
fn the_window_grants_the_title_bar_and_every_command_its_own_permission() -> TestResult {
    let capability = capability()?;
    let permissions = strings(&capability, "permissions")?;
    let granted: BTreeSet<&str> = permissions.iter().copied().collect();
    let expected: BTreeSet<&str> = [
        "core:default",
        "core:window:allow-minimize",
        "core:window:allow-toggle-maximize",
        "core:window:allow-close",
        "core:window:allow-start-dragging",
        "allow-health-overview",
        "allow-health-events",
        "allow-minidumps",
        "allow-reveal-minidump",
        "allow-disks-overview",
        "allow-scan-start",
        "allow-scan-status",
        "allow-reveal-path",
        "allow-cleanup-preview",
        "allow-cleanup-run",
        "allow-updates-status",
        "allow-updates-check",
        "allow-updates-run",
        "allow-updates-tools",
        "allow-open-update-tool",
        "allow-runners-present",
        "allow-runners-overview",
        "allow-mode-start",
        "allow-mode-status",
        "allow-network-overview",
        "allow-network-probe",
        "allow-speed-test-start",
        "allow-speed-test-status",
        "allow-devices-overview",
        "allow-devices-scan",
        "allow-startup-overview",
        "allow-startup-set",
        "allow-services-overview",
        "allow-service-set",
        "allow-alerts-status",
        "allow-alerts-save-bot",
        "allow-alerts-import-legacy",
        "allow-alerts-forget-bot",
        "allow-alerts-test",
        "allow-alerts-set-sending",
        "allow-claude-status",
        "allow-claude-connect",
        "allow-sensors-live",
        "allow-sensors-history",
        "allow-autostart-status",
        "allow-autostart-set",
        "allow-optimize-overview",
        "allow-optimize-preview",
        "allow-optimize-apply",
        "allow-optimize-journal",
        "allow-optimize-revert",
        "allow-explorer-restart",
        "allow-log-ui-error",
        "allow-overview",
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
