//! The overview: one answer that gathers a part for each screen from caches and cheap reads, in parallel.
//!
//! Each part is its own `Result`, so one failing source leaves the rest shown. The tones and the attention list come
//! from `vitals_core::overview`; nothing here judges a value.

use std::thread::ScopedJoinHandle;

use chrono::{Days, Local, Utc};
use tauri::State;
use vitals_core::alerts::RUNNERS_KEY;
use vitals_core::overview::{self, CRASH_DAYS};
use vitals_ipc::{
    CommandErrorBody, CommandErrorKind, DisksPart, ErrorsPart, NetworkPart, OptimizePart, Overview,
    Part, PartId, RunnersPart, SensorsPart, StartupPart, Tone, UpdatesPart,
};

use super::{AppState, CommandError, open};
use crate::collector;

const DAY_SECONDS: i64 = 24 * 60 * 60;

/// The answer of a part whose thread ended without one.
fn stopped(part: &str) -> CommandErrorBody {
    CommandErrorBody {
        kind: CommandErrorKind::Io,
        message: format!("{part} stopped"),
    }
}

/// The part a thread read, or the reason it has none.
fn joined<T>(handle: ScopedJoinHandle<'_, Result<T, CommandError>>, part: &str) -> Part<T> {
    match handle.join() {
        Ok(read) => read.map_err(|error| CommandErrorBody::from(&error)),
        Err(_) => Err(stopped(part)),
    }
}

/// The part of the attention list for one answered part: nothing for a part that failed.
fn tone_of<T>(
    id: PartId,
    part: &Part<T>,
    tone: impl Fn(&T) -> Option<Tone>,
) -> Option<(PartId, Option<Tone>)> {
    part.as_ref().ok().map(|part| (id, tone(part)))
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
    ))
}

fn disks_of() -> DisksPart {
    let drives: Vec<_> = vitals_win::disks::physical_disks()
        .iter()
        .map(|disk| disk.health)
        .collect();
    let system_drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_owned());
    overview::disks_part(
        &vitals_win::disks::volumes(),
        &drives,
        system_drive.trim_end_matches(':'),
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
    let latest = open(state)?.latest_sensor_sample()?;
    Ok(overview::sensors_part(latest, now))
}

fn startup_of() -> StartupPart {
    #[cfg(windows)]
    let weights = vitals_win::startup::weights();
    #[cfg(not(windows))]
    let weights = Vec::new();
    overview::startup_part(&weights)
}

fn network_of(state: &AppState, now: i64) -> Result<NetworkPart, CommandError> {
    let samples = open(state)?.net_samples_since(now - DAY_SECONDS)?;
    Ok(overview::network_part(
        samples.last().map(|sample| &sample.internet),
    ))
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
        let disks = scope.spawn(|| Ok(disks_of()));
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
        let tones: Vec<_> = [
            tone_of(PartId::Errors, &errors, |part| part.tone),
            tone_of(PartId::Disks, &disks, |part| part.tone),
            runners
                .as_ref()
                .and_then(|part| tone_of(PartId::Runners, part, |part| part.tone)),
            tone_of(PartId::Sensors, &sensors, |part| part.tone),
            tone_of(PartId::Startup, &startup, |part| part.tone),
            tone_of(PartId::Updates, &updates, |part| part.tone),
            tone_of(PartId::Network, &network, |part| part.tone),
            tone_of(PartId::Optimize, &optimize, |part| part.tone),
        ]
        .into_iter()
        .flatten()
        .collect();
        Overview {
            errors,
            disks,
            runners,
            sensors,
            startup,
            updates,
            network,
            optimize,
            attention: overview::attention_of(&tones),
        }
    })
}
