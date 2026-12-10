//! Handing one admin action to the elevated exe under UAC and reading its report back.

use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;

#[cfg(windows)]
#[path = "windows.rs"]
mod windows;

pub const FLAG: &str = "--elevated";

#[derive(Debug, thiserror::Error)]
pub enum ElevatedError {
    #[error("the user declined the admin rights")]
    Declined,
    #[error("the admin action failed: {0}")]
    Failed(String),
    /// The action started but its report did not come back: it may have done some of its work
    #[error("the admin action ended without a report: {0}")]
    Unknown(String),
}

/// Hands `request` to the elevated exe for `action` and reads back its report.
#[cfg(windows)]
pub fn run<Q: Serialize, R: DeserializeOwned>(
    action: &str,
    request: &Q,
    work_dir: &Path,
) -> Result<R, ElevatedError> {
    use windows::{Elevated, run_elevated};

    let failed = |message: String| ElevatedError::Failed(message);
    let request_path = work_dir.join(format!("elevated-{action}.json"));
    let report = work_dir.join(format!("elevated-{action}-report.json"));
    let _ = std::fs::remove_file(&report);
    let body = serde_json::to_string(request).map_err(|error| failed(error.to_string()))?;
    std::fs::write(&request_path, body).map_err(|error| failed(error.to_string()))?;
    let exe = std::env::current_exe().map_err(|error| failed(error.to_string()))?;
    let parameters = format!(
        "{FLAG} {action} \"{}\" \"{}\"",
        request_path.display(),
        report.display()
    );
    let outcome = run_elevated(&exe, &parameters);
    let _ = std::fs::remove_file(&request_path);
    match outcome {
        Elevated::Declined => Err(ElevatedError::Declined),
        Elevated::Failed(message) => Err(failed(message)),
        Elevated::Lost(message) => Err(ElevatedError::Unknown(message)),
        Elevated::Exited(code) if code != 0 => {
            Err(ElevatedError::Unknown(format!("exit code {code}")))
        }
        Elevated::Exited(_) => {
            let unknown = |message: String| ElevatedError::Unknown(message);
            let text =
                std::fs::read_to_string(&report).map_err(|error| unknown(error.to_string()))?;
            let _ = std::fs::remove_file(&report);
            serde_json::from_str(&text).map_err(|error| unknown(error.to_string()))
        }
    }
}

#[cfg(not(windows))]
pub fn run<Q: Serialize, R: DeserializeOwned>(
    _: &str,
    _: &Q,
    _: &Path,
) -> Result<R, ElevatedError> {
    Err(ElevatedError::Failed(
        "admin actions exist only on Windows".to_owned(),
    ))
}
