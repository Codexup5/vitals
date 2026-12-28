//! The overview: one answer that gathers a part for each screen from caches and cheap reads, in parallel.
//!
//! Each part is its own `Result`, so one failing source leaves the rest shown. The tones and the attention list come
//! from `vitals_core::overview`; nothing here judges a value.

use std::sync::mpsc;
use std::thread::ScopedJoinHandle;
use std::time::Duration;

use chrono::{Days, Local, Utc};
use tauri::State;
use vitals_core::alerts::RUNNERS_KEY;
use vitals_core::overview::{self, CRASH_DAYS};
use vitals_core::trend::TREND_SECONDS;
use vitals_ipc::{
    CommandErrorBody, CommandErrorKind, DisksPart, ErrorsPart, NetworkPart, OptimizePart, Overview,
    Part, RunnersPart, ScanResult, SensorsPart, StartupPart, UpdatesPart,
};

use super::disks::latest_scan;
use super::{AppState, CommandError, open};
use crate::collector;

/// One sample over the trend window: its slots are counted from the newest sample, so the first one can be a little
/// older than the window
const TREND_READ_SECONDS: i64 = TREND_SECONDS + 5 * 60;
/// Under the 15 s after which the window gives up on the whole answer
const DISKS_DEADLINE: Duration = Duration::from_secs(10);

/// The answer of a part whose thread ended without one.
fn stopped(part: &str) -> CommandErrorBody {
    CommandErrorBody {
        kind: CommandErrorKind::Io,
        message: format!("{part} stopped"),
    }
}

/// The part a thread read, or the reason it has none. A panic reaches this only in a debug build: the release aborts.
fn joined<T>(handle: ScopedJoinHandle<'_, Result<T, CommandError>>, part: &str) -> Part<T> {
    match handle.join() {
        Ok(read) => read.map_err(|error| CommandErrorBody::from(&error)),
        Err(_) => Err(stopped(part)),
    }
}

fn errors_of(state: &AppState) -> Result<ErrorsPart, CommandError> {
    let storage = open(state)?;
    let today = Local::now().date_naive();
    let from = today
        .checked_sub_days(Days::new(u64::from(CRASH_DAYS - 1)))
        .unwrap_or(today);
    let summary = collector::summary_from(&storage, today)?;
    let days = storage.days_between(from, today)?;
    let has_history = storage.first_day()?.is_some();
    Ok(overview::errors_part(
        summary.days_without_crash,
        has_history,
        &days,
        today,
    ))
}

/// The last saved home scan, for the shares of the disk; one that cannot be read leaves the answer without them.
fn scan_of(state: &AppState) -> Option<ScanResult> {
    latest_scan(state).unwrap_or_else(|error| {
        tracing::warn!("the stored scan was not read for the overview: {error}");
        None
    })
}

/// The drives, or an error once [`DISKS_DEADLINE`] is over: a failing drive can hold its WMI query for long, and the
/// other parts do not wait for it. The thread is left to end on its own.
fn disks_in_time(scan: Option<ScanResult>) -> Result<DisksPart, CommandError> {
    let (sender, receiver) = mpsc::channel();
    std::thread::Builder::new()
        .name("overview-disks".to_owned())
        .spawn(move || {
            // Nobody waits any more once the deadline is over
            let _ = sender.send(disks_of(scan.as_ref()));
        })?;
    receiver
        .recv_timeout(DISKS_DEADLINE)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::TimedOut, error).into())
}

fn disks_of(scan: Option<&ScanResult>) -> DisksPart {
    let drives: Vec<_> = vitals_win::disks::physical_disks()
        .iter()
        .map(|disk| disk.health)
        .collect();
    let system_drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_owned());
    overview::disks_part(
        &vitals_win::disks::volumes(),
        &drives,
        system_drive.trim_end_matches(':'),
        scan,
    )
}

/// `None`: there are no runners on this PC.
fn runners_of(state: &AppState, now: i64) -> Result<Option<RunnersPart>, CommandError> {
    if !vitals_win::runners::is_present() {
        return Ok(None);
    }
    let counted = open(state)?
        .setting(RUNNERS_KEY)?
        .and_then(|text| overview::runners_seen(&text, now));
    Ok(Some(overview::runners_part(
        counted,
        vitals_win::runners::is_docker_running(),
    )))
}

fn sensors_of(state: &AppState, now: i64) -> Result<SensorsPart, CommandError> {
    let samples = open(state)?.sensor_samples_since(now - TREND_READ_SECONDS)?;
    let ram_total_bytes = vitals_win::system::memory_status().map(|(total, _)| total);
    Ok(overview::sensors_part(&samples, ram_total_bytes, now))
}

fn startup_of() -> StartupPart {
    #[cfg(windows)]
    let weights = vitals_win::startup::weights();
    #[cfg(not(windows))]
    let weights = Vec::new();
    overview::startup_part(&weights)
}

fn network_of(state: &AppState, now: i64) -> Result<NetworkPart, CommandError> {
    let samples = open(state)?.net_samples_since(now - TREND_READ_SECONDS)?;
    Ok(overview::network_part(&samples, now))
}

#[cfg_attr(
    windows,
    allow(clippy::unnecessary_wraps, reason = "an error only on other systems")
)]
fn optimize_of(state: &AppState) -> Result<OptimizePart, CommandError> {
    #[cfg(windows)]
    {
        let machine = vitals_win::optimize::Windows {
            work_dir: state.data_dir.clone(),
        };
        let facts = vitals_win::optimize::facts();
        let rows = vitals_core::optimize::plan::rows_of(&machine, &facts);
        Ok(overview::optimize_part(&rows))
    }
    #[cfg(not(windows))]
    {
        let _ = state;
        Err(CommandError::Invalid(
            "the optimizer exists only on Windows".to_owned(),
        ))
    }
}

/// Each source on a thread of its own, so the slowest decides the wait. Async: the readings leave the main thread.
#[tauri::command(async)]
pub fn overview(state: State<'_, AppState>) -> Overview {
    let state: &AppState = &state;
    let now = Utc::now().timestamp();
    std::thread::scope(|scope| {
        let errors = scope.spawn(|| errors_of(state));
        let disks = scope.spawn(|| disks_in_time(scan_of(state)));
        let runners = scope.spawn(|| runners_of(state, now));
        let sensors = scope.spawn(|| sensors_of(state, now));
        let startup = scope.spawn(|| Ok(startup_of()));
        let updates = scope.spawn(|| Ok(overview::updates_part(&state.updates.status())));
        let network = scope.spawn(|| network_of(state, now));
        let optimize = scope.spawn(|| optimize_of(state));
        let errors: Part<ErrorsPart> = joined(errors, "errors");
        let disks: Part<DisksPart> = joined(disks, "disks");
        let runners: Option<Part<RunnersPart>> = joined(runners, "runners").transpose();
        let sensors = joined(sensors, "sensors");
        let startup: Part<StartupPart> = joined(startup, "startup");
        let updates: Part<UpdatesPart> = joined(updates, "updates");
        let network = joined(network, "network");
        let optimize = joined(optimize, "optimize");
        overview::with_attention(Overview {
            errors,
            disks,
            runners,
            sensors,
            startup,
            updates,
            network,
            optimize,
            attention: Vec::new(),
            checked_at: now,
            uptime_seconds: vitals_win::system::uptime_ms() / 1000,
        })
    })
}
