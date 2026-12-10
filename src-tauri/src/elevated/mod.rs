//! The admin actions of the brief, §1 p.10: `vitals.exe --elevated <action> <request> <report>`. The same exe runs
//! under UAC for one action and exits; a refusal at the prompt means the action does not run. The request and the
//! report are JSON files in `%APPDATA%\Vitals`, so no argument of the command line needs quoting.
//!
//! The elevated side trusts nothing in a request: every action checks it again as if a stranger wrote it.

use std::process::ExitCode;

use vitals_win::elevated::FLAG;

/// What an action does in the elevated process: the request in, the report out, as JSON.
type Perform = fn(&str) -> Result<String, String>;

fn action_of(name: &str) -> Option<Perform> {
    match name {
        vitals_win::cleanup::elevated::ACTION => Some(vitals_win::cleanup::elevated::perform),
        vitals_win::startup::elevated::ACTION => Some(vitals_win::startup::elevated::perform),
        vitals_win::services::elevated::ACTION => Some(vitals_win::services::elevated::perform),
        vitals_core::optimize::elevated::ACTION => Some(vitals_win::optimize::perform),
        _ => None,
    }
}

/// Runs in the elevated process when its arguments ask for an action; `None` for a normal start.
pub fn handle(args: &[String]) -> Option<ExitCode> {
    if args.get(1).map(String::as_str) != Some(FLAG) {
        return None;
    }
    let outcome = (|| -> Result<(), String> {
        let perform = args
            .get(2)
            .and_then(|name| action_of(name))
            .ok_or("unknown elevated action")?;
        let (request, report) = (
            args.get(3).ok_or("no request")?,
            args.get(4).ok_or("no report")?,
        );
        let text = std::fs::read_to_string(request).map_err(|error| error.to_string())?;
        let body = perform(&text)?;
        std::fs::write(report, body).map_err(|error| error.to_string())
    })();
    Some(if outcome.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_normal_start_is_not_an_elevated_action() {
        assert!(handle(&["vitals.exe".to_owned()]).is_none());
        assert!(
            handle(&[
                "vitals.exe".to_owned(),
                FLAG.to_owned(),
                "format-c".to_owned()
            ])
            .is_some()
        );
    }

    #[test]
    fn exactly_four_actions_are_known() {
        for name in [
            "clean-windows-temp",
            "startup-approve",
            "service-start",
            "optimize-apply",
        ] {
            assert!(action_of(name).is_some(), "{name}");
        }
        for name in ["format-c", "optimize", "Clean-Windows-Temp", ""] {
            assert!(action_of(name).is_none(), "{name:?}");
        }
    }

    #[test]
    fn an_unknown_action_fails_without_reading_a_request() {
        let dir = std::env::temp_dir().join(format!("vitals-elevated-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (request, report) = (dir.join("request.json"), dir.join("report.json"));
        std::fs::write(&request, "{}").unwrap();
        for name in ["format-c", "optimize", "Clean-Windows-Temp", ""] {
            let args = [
                "vitals.exe",
                FLAG,
                name,
                request.to_str().unwrap(),
                report.to_str().unwrap(),
            ]
            .map(str::to_owned);
            let code = handle(&args).unwrap();
            assert_eq!(
                format!("{code:?}"),
                format!("{:?}", ExitCode::FAILURE),
                "{name:?}"
            );
            assert!(!report.exists(), "{name:?} wrote a report");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
