//! One check of the alerts after a pass of the collector: what the log of events holds, the free space of C:, the
//! runners; what `alerts::evaluate` makes of them is said through the bot, or written to the log with the reason it
//! was not.

use std::path::Path;

use vitals_core::alerts::{
    AlertTexts, AlertsError, RUNNERS_KEY, Runners, STATE_KEY, append_log, computer_name, deliver,
    evaluate, is_sending, read_state, texts,
};
use vitals_store::{Storage, StorageError};
use vitals_win::alerts as windows;

fn stored(error: StorageError) -> AlertsError {
    AlertsError::Storage(error.into())
}

/// One check after a pass of the collector; it never stops the collector, a failure is logged.
pub fn check(db_path: &Path, data_dir: &Path, is_russian: bool, now: i64) {
    if let Err(error) = check_once(db_path, data_dir, is_russian, now) {
        tracing::warn!("the alerts check failed: {error}");
    }
}

fn check_once(
    db_path: &Path,
    data_dir: &Path,
    is_russian: bool,
    now: i64,
) -> Result<(), AlertsError> {
    let storage = Storage::open(db_path).map_err(stored)?;
    let state = read_state(&storage, now)?;
    let found = storage
        .alert_events_since(state.last_check.unwrap_or(now))
        .map_err(stored)?;
    let free_c_gb = vitals_win::system::fast_facts()
        .disks
        .iter()
        .find(|(letter, _)| *letter == 'C')
        .map(|(_, free)| vitals_core::system::round1(gigabytes(*free)));
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let (runners, counted) = watch_runners();
    if let Some((online, total)) = counted {
        let seen = serde_json::json!({ "online": online, "total": total, "at": now });
        storage
            .set_setting(RUNNERS_KEY, &seen.to_string())
            .map_err(stored)?;
    }
    let (alerts, next) = evaluate(&state, &found, free_c_gb, &runners, now, &today);
    storage
        .set_setting(STATE_KEY, &serde_json::to_string(&next)?)
        .map_err(stored)?;
    if alerts.is_empty() {
        return Ok(());
    }
    let texts = AlertTexts::of(is_russian);
    let lines = texts::lines(&alerts, texts);
    let bot = windows::load_bot(data_dir);
    let record = deliver(
        lines,
        now,
        is_sending(&storage)?,
        bot.as_ref(),
        |bot, text| windows::send(bot, text, data_dir),
        &computer_name(),
    );
    tracing::info!(
        "alerts: {} lines, sent: {}",
        record.lines.len(),
        record.was_sent
    );
    append_log(data_dir, &record)
}

#[allow(
    clippy::cast_precision_loss,
    reason = "a free space in bytes is shown with one decimal of a gigabyte"
)]
fn gigabytes(bytes: u64) -> f64 {
    bytes as f64 / 1_073_741_824.0
}

/// The runners are watched only while Docker Desktop runs, as the old alerts did; with them, how many are online.
fn watch_runners() -> (Runners, Option<(u32, u32)>) {
    use vitals_ipc::{GithubAccess, RunnerStatus};

    let is_docker_running = vitals_win::system::running_exes().iter().any(|exe| {
        exe.file_name()
            .is_some_and(|name| name.eq_ignore_ascii_case("Docker Desktop.exe"))
    });
    if !is_docker_running {
        return (Runners::DockerOff, None);
    }
    let overview = vitals_win::runners::overview();
    if overview.github != GithubAccess::Ok {
        return (Runners::Unknown, None);
    }
    let offline: Vec<String> = overview
        .runners
        .iter()
        .filter(|runner| runner.status == Some(RunnerStatus::Offline))
        .map(|runner| runner.name.clone())
        .collect();
    let total = u32::try_from(overview.runners.len()).unwrap_or(u32::MAX);
    let online = total.saturating_sub(u32::try_from(offline.len()).unwrap_or(u32::MAX));
    let runners = if offline.is_empty() {
        Runners::Online
    } else {
        Runners::Offline(offline)
    };
    (runners, Some((online, total)))
}
