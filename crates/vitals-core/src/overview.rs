//! The overview: the tone of each part and the list that needs attention, decided once for the window.
//!
//! Every function is pure: the command reads the sources and hands the values here, the window draws what comes back.

use vitals_ipc::{
    CPU_HOT_C, CPU_WARM_C, DayRow, DiskHealth, DisksPart, ErrorsPart, Focus, ImpactLevel,
    NetworkPart, OptimizePart, Overview, Part, PartId, Probe, RunnerCount, RunnerStatus,
    RunnersPart, SensorPoint, SensorsPart, StartupPart, SystemVolume, Tone, TweakRow, TweakState,
    UpdatesPart, UpdatesPhase, UpdatesStatus, Volume,
};

use crate::alerts::DISK_MIN_GB;

/// The age past which a stored runner count or sensor sample is no current reading: three collector samples
pub const FRESH_SECONDS: i64 = 900;

/// The days the crash-like count looks back over, today included
pub const CRASH_DAYS: u32 = 30;

const GIB: u64 = 1024 * 1024 * 1024;

/// A count that fits the wire type; a longer list is capped, never wrapped.
fn count_of(len: usize) -> u32 {
    u32::try_from(len).unwrap_or(u32::MAX)
}

/// A reading taken at `time` still counts at `now`, both Unix seconds.
pub fn is_fresh(time: i64, now: i64) -> bool {
    now.saturating_sub(time) <= FRESH_SECONDS
}

/// The crash streak and the crash-like events of the last [`CRASH_DAYS`] days.
///
/// `days` are the rows of that window: the caller reads them, this sums what they hold.
pub fn errors_part(
    days_without_crash: Option<i64>,
    has_history: bool,
    days: &[DayRow],
) -> ErrorsPart {
    let crash_like = days
        .iter()
        .map(|row| {
            let counts = &row.counts;
            counts
                .crashes
                .saturating_add(counts.bsod)
                .saturating_add(counts.whea)
                .saturating_add(counts.gpu_reset)
                .saturating_add(counts.app_crashes)
        })
        .fold(0_u32, u32::saturating_add);
    let tone = if !has_history {
        None
    } else if days_without_crash == Some(0) {
        Some(Tone::Danger)
    } else if crash_like > 0 {
        Some(Tone::Warn)
    } else {
        Some(Tone::Ok)
    };
    ErrorsPart {
        days_without_crash,
        has_history,
        crash_like,
        tone,
    }
}

/// The share of a volume in use, 0 to 100, rounded half up.
fn used_pct(total: u64, free: u64) -> u8 {
    if total == 0 {
        return 0;
    }
    let used = u128::from(total.saturating_sub(free));
    let total = u128::from(total);
    let pct = ((used * 100 + total / 2) / total).min(100);
    u8::try_from(pct).unwrap_or(100)
}

/// The system volume with its free space, and the tone of the drives and of the free space.
pub fn disks_part(volumes: &[Volume], drives: &[DiskHealth], system_drive: &str) -> DisksPart {
    let chosen = volumes
        .iter()
        .find(|volume| volume.letter.eq_ignore_ascii_case(system_drive))
        .or_else(|| volumes.first());
    let volume = chosen.map(|volume| SystemVolume {
        letter: volume.letter.clone(),
        free_bytes: volume.free_bytes,
        used_pct: used_pct(volume.total_bytes, volume.free_bytes),
    });
    let from_health = if drives.contains(&DiskHealth::Unhealthy) {
        Some(Tone::Danger)
    } else if drives.contains(&DiskHealth::Warning) {
        Some(Tone::Warn)
    } else if !drives.is_empty() && drives.iter().all(|health| *health == DiskHealth::Healthy) {
        Some(Tone::Ok)
    } else {
        None
    };
    let is_low = chosen.is_some_and(|volume| volume.free_bytes < u64::from(DISK_MIN_GB) * GIB);
    let tone = match from_health {
        _ if chosen.is_none() => None,
        Some(Tone::Danger) => Some(Tone::Danger),
        _ if is_low => Some(Tone::Warn),
        other => other,
    };
    DisksPart { volume, tone }
}

/// The runner count of the alerts check's cache, when it was written within [`FRESH_SECONDS`] of `now`.
pub fn runners_seen(text: &str, now: i64) -> Option<RunnerCount> {
    let seen: serde_json::Value = serde_json::from_str(text).ok()?;
    let at = seen.get("at")?.as_i64()?;
    let count = |key: &str| {
        seen.get(key)?
            .as_u64()
            .and_then(|value| u32::try_from(value).ok())
    };
    is_fresh(at, now).then_some(RunnerCount {
        online: count("online")?,
        total: count("total")?,
    })
}

/// How many runners GitHub reports online: one it no longer lists has no status and does not count as online.
pub fn count_runners(statuses: impl IntoIterator<Item = Option<RunnerStatus>>) -> RunnerCount {
    let mut count = RunnerCount {
        online: 0,
        total: 0,
    };
    for status in statuses {
        count.total = count.total.saturating_add(1);
        if status == Some(RunnerStatus::Online) {
            count.online = count.online.saturating_add(1);
        }
    }
    count
}

/// The runners with the Docker state and their tone. A count made before Docker stopped says nothing now.
pub fn runners_part(counted: Option<RunnerCount>, is_docker_running: bool) -> RunnersPart {
    let counted = counted.filter(|_| is_docker_running);
    let tone = counted.and_then(|count| {
        if count.total == 0 {
            None
        } else if count.online == count.total {
            Some(Tone::Ok)
        } else if count.online == 0 {
            Some(Tone::Danger)
        } else {
            Some(Tone::Warn)
        }
    });
    RunnersPart {
        counted,
        is_docker_running,
        tone,
    }
}

/// The latest sensor sample while it is fresh, with the tone of the processor temperature.
pub fn sensors_part(latest: Option<SensorPoint>, now: i64) -> SensorsPart {
    let sample = latest.filter(|point| is_fresh(point.time, now));
    let tone = sample.and_then(|point| point.cpu_temp_c).map(cpu_temp_tone);
    SensorsPart { sample, tone }
}

/// The tone of a processor temperature in degrees Celsius.
pub fn cpu_temp_tone(temp_c: f64) -> Tone {
    if temp_c >= CPU_HOT_C {
        Tone::Danger
    } else if temp_c >= CPU_WARM_C {
        Tone::Warn
    } else {
        Tone::Ok
    }
}

/// What the overview needs of a startup program: whether it starts with Windows and how much it costs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartupWeight {
    pub is_enabled: bool,
    pub level: Option<ImpactLevel>,
}

/// The programs that start with Windows and how many of them weigh much.
pub fn startup_part(weights: &[StartupWeight]) -> StartupPart {
    let starting = weights.iter().filter(|weight| weight.is_enabled).count();
    let heavy = weights
        .iter()
        .filter(|weight| weight.is_enabled && weight.level == Some(ImpactLevel::High))
        .count();
    let tone = if weights.is_empty() {
        None
    } else if heavy > 0 {
        Some(Tone::Warn)
    } else {
        Some(Tone::Ok)
    };
    StartupPart {
        listed: count_of(weights.len()),
        starting: count_of(starting),
        heavy: count_of(heavy),
        tone,
    }
}

/// The updates waiting and their tone: a pending update is something to do, never an attention.
pub fn updates_part(status: &UpdatesStatus) -> UpdatesPart {
    let pending = status.packages.len();
    let tone = if status.no_winget {
        None
    } else if pending > 0 {
        Some(Tone::Todo)
    } else if status.checked_at.is_some() {
        Some(Tone::Ok)
    } else {
        None
    };
    UpdatesPart {
        pending: count_of(pending),
        is_busy: status.phase != UpdatesPhase::Idle,
        checked_at: status.checked_at,
        no_winget: status.no_winget,
        tone,
    }
}

/// The last probe of the internet and its tone.
pub fn network_part(latest: Option<&Probe>) -> NetworkPart {
    NetworkPart {
        internet: latest.copied(),
        tone: latest.map(probe_tone),
    }
}

/// No reply is a problem, a lost packet is a warning, a clean burst is fine.
pub fn probe_tone(probe: &Probe) -> Tone {
    if probe.avg_ms.is_none() {
        Tone::Danger
    } else if probe.loss_pct > 0.0 {
        Tone::Warn
    } else {
        Tone::Ok
    }
}

/// The base settings still to apply, those that hold, and those on offer.
pub fn optimize_part(rows: &[TweakRow]) -> OptimizePart {
    let offered_rows = || {
        rows.iter()
            .filter(|row| row.focus == Focus::Base && row.unmet.is_none())
    };
    let todo = offered_rows()
        .filter(|row| row.is_default && row.state == TweakState::Todo)
        .count();
    let held = offered_rows()
        .filter(|row| row.state == TweakState::Done)
        .count();
    OptimizePart {
        todo: count_of(todo),
        held: count_of(held),
        offered: count_of(offered_rows().count()),
        tone: Some(if todo > 0 { Tone::Todo } else { Tone::Ok }),
    }
}

/// The parts that need attention: warnings and dangers, the dangers first, each in the given order.
pub fn attention_of(tones: &[(PartId, Option<Tone>)]) -> Vec<PartId> {
    let mut needing: Vec<_> = tones
        .iter()
        .filter(|(_, tone)| tone.is_some_and(Tone::is_attention))
        .collect();
    needing.sort_by_key(|(_, tone)| *tone != Some(Tone::Danger));
    needing.into_iter().map(|(part, _)| *part).collect()
}

/// The overview with its attention list filled from its parts, in module order; a part that failed is not judged.
pub fn with_attention(mut overview: Overview) -> Overview {
    fn tone_of<T>(part: &Part<T>, tone: impl Fn(&T) -> Option<Tone>) -> Option<Tone> {
        part.as_ref().ok().and_then(tone)
    }
    let runners = overview
        .runners
        .as_ref()
        .and_then(|part| tone_of(part, |part| part.tone));
    overview.attention = attention_of(&[
        (PartId::Errors, tone_of(&overview.errors, |part| part.tone)),
        (PartId::Disks, tone_of(&overview.disks, |part| part.tone)),
        (PartId::Runners, runners),
        (
            PartId::Sensors,
            tone_of(&overview.sensors, |part| part.tone),
        ),
        (
            PartId::Startup,
            tone_of(&overview.startup, |part| part.tone),
        ),
        (
            PartId::Updates,
            tone_of(&overview.updates, |part| part.tone),
        ),
        (
            PartId::Network,
            tone_of(&overview.network, |part| part.tone),
        ),
        (
            PartId::Optimize,
            tone_of(&overview.optimize, |part| part.tone),
        ),
    ]);
    overview
}

#[cfg(test)]
mod tests {
    use vitals_ipc::{
        CommandErrorBody, CommandErrorKind, DayCounts, Effect, Focus, Rights, TweakId, TweakState,
        UpdatesPhase, ValueChange,
    };

    use super::*;

    const GIB: u64 = 1024 * 1024 * 1024;

    fn day(crashes: u32, app_crashes: u32, errors: u32) -> DayRow {
        DayRow {
            day: "2026-12-01".to_owned(),
            counts: DayCounts {
                crashes,
                app_crashes,
                errors,
                ..DayCounts::default()
            },
        }
    }

    #[test]
    fn a_quiet_month_with_many_errors_is_ok() {
        let part = errors_part(Some(12), true, &[day(0, 0, 40)]);
        assert_eq!(part.crash_like, 0);
        assert_eq!(part.days_without_crash, Some(12));
        assert!(part.has_history);
        assert_eq!(part.tone, Some(Tone::Ok));
    }

    #[test]
    fn crash_like_events_make_a_warning_and_a_crash_today_a_danger() {
        let noisy = errors_part(Some(3), true, &[day(2, 1, 0), day(0, 4, 0)]);
        assert_eq!(noisy.crash_like, 7);
        assert_eq!(noisy.tone, Some(Tone::Warn));
        let today = errors_part(Some(0), true, &[day(1, 0, 0)]);
        assert_eq!(today.crash_like, 1);
        assert_eq!(today.tone, Some(Tone::Danger));
    }

    #[test]
    fn only_the_crash_like_kinds_count() {
        let counted = DayRow {
            day: "2026-12-01".to_owned(),
            counts: DayCounts {
                bsod: 1,
                whea: 1,
                gpu_reset: 1,
                ..DayCounts::default()
            },
        };
        assert_eq!(errors_part(Some(5), true, &[counted]).crash_like, 3);
        let ignored = DayRow {
            day: "2026-12-01".to_owned(),
            counts: DayCounts {
                nv_container: 5,
                iommu: 5,
                errors: 5,
                ..DayCounts::default()
            },
        };
        let part = errors_part(Some(5), true, &[ignored]);
        assert_eq!(part.crash_like, 0);
        assert_eq!(part.tone, Some(Tone::Ok));
    }

    #[test]
    fn errors_without_a_count_are_fine_and_without_history_are_not_judged() {
        let counted_later = errors_part(None, true, &[]);
        assert_eq!(counted_later.days_without_crash, None);
        assert_eq!(counted_later.tone, Some(Tone::Ok));
        let fresh = errors_part(None, false, &[]);
        assert!(!fresh.has_history);
        assert_eq!(fresh.tone, None);
    }

    fn volume(letter: &str, total: u64, free: u64) -> Volume {
        Volume {
            letter: letter.to_owned(),
            label: String::new(),
            total_bytes: total,
            free_bytes: free,
        }
    }

    #[test]
    fn the_disks_part_reads_the_system_volume() {
        let part = disks_part(
            &[
                volume("D", 100 * GIB, 90 * GIB),
                volume("C", 200 * GIB, 50 * GIB),
            ],
            &[DiskHealth::Healthy],
            "C",
        );
        let volume = part.volume.expect("the system volume");
        assert_eq!(volume.letter, "C");
        assert_eq!(volume.free_bytes, 50 * GIB);
        assert_eq!(volume.used_pct, 75);
        assert_eq!(part.tone, Some(Tone::Ok));
    }

    #[test]
    fn the_disks_part_falls_back_to_the_first_volume_and_has_none_without_any() {
        let part = disks_part(&[volume("D", 100 * GIB, 90 * GIB)], &[], "C");
        let volume = part.volume.expect("the first volume");
        assert_eq!(volume.letter, "D");
        assert_eq!(volume.used_pct, 10);
        assert_eq!(part.tone, None);
        let empty = disks_part(&[], &[DiskHealth::Healthy], "C");
        assert_eq!(empty.volume, None);
        assert_eq!(empty.tone, None);
    }

    #[test]
    fn the_disks_tone_is_the_worst_drive() {
        let tone = |healths: &[DiskHealth]| {
            disks_part(&[volume("C", 200 * GIB, 100 * GIB)], healths, "C").tone
        };
        assert_eq!(
            tone(&[
                DiskHealth::Healthy,
                DiskHealth::Unhealthy,
                DiskHealth::Warning
            ]),
            Some(Tone::Danger)
        );
        assert_eq!(
            tone(&[DiskHealth::Healthy, DiskHealth::Warning]),
            Some(Tone::Warn)
        );
        assert_eq!(
            tone(&[DiskHealth::Healthy, DiskHealth::Healthy]),
            Some(Tone::Ok)
        );
        assert_eq!(tone(&[DiskHealth::Healthy, DiskHealth::Unknown]), None);
        assert_eq!(tone(&[]), None);
    }

    #[test]
    fn a_used_share_rounds_and_a_zero_volume_is_zero() {
        let used = |total, free| {
            disks_part(&[volume("C", total, free)], &[], "C")
                .volume
                .map(|volume| volume.used_pct)
        };
        assert_eq!(used(3, 2), Some(33));
        assert_eq!(used(3, 1), Some(67));
        assert_eq!(used(0, 0), Some(0));
        assert_eq!(used(10, 20), Some(0));
    }

    #[test]
    fn little_free_space_on_the_system_volume_raises_the_tone_to_a_warning() {
        let tone = |free_gib: u64, healths: &[DiskHealth]| {
            disks_part(&[volume("C", 200 * GIB, free_gib * GIB)], healths, "C").tone
        };
        assert_eq!(tone(49, &[DiskHealth::Healthy]), Some(Tone::Warn));
        assert_eq!(tone(50, &[DiskHealth::Healthy]), Some(Tone::Ok));
        assert_eq!(tone(49, &[]), Some(Tone::Warn));
        assert_eq!(tone(49, &[DiskHealth::Unhealthy]), Some(Tone::Danger));
    }

    #[test]
    fn the_runners_tone_follows_how_many_answer() {
        let tone = |online, total| runners_part(Some(RunnerCount { online, total }), true).tone;
        assert_eq!(tone(2, 2), Some(Tone::Ok));
        assert_eq!(tone(1, 2), Some(Tone::Warn));
        assert_eq!(tone(0, 2), Some(Tone::Danger));
        assert_eq!(tone(0, 0), None);
        let unknown = runners_part(None, false);
        assert_eq!(unknown.counted, None);
        assert!(!unknown.is_docker_running);
        assert_eq!(unknown.tone, None);
        assert!(runners_part(None, true).is_docker_running);
    }

    #[test]
    fn a_count_made_before_docker_stopped_is_dropped() {
        let stopped = runners_part(
            Some(RunnerCount {
                online: 2,
                total: 2,
            }),
            false,
        );
        assert_eq!(stopped.counted, None);
        assert_eq!(stopped.tone, None);
    }

    #[test]
    fn a_runner_github_no_longer_lists_is_not_online() {
        let count = count_runners([
            Some(RunnerStatus::Online),
            Some(RunnerStatus::Offline),
            None,
        ]);
        assert_eq!((count.online, count.total), (1, 3));
        let gone = count_runners([Some(RunnerStatus::Offline), None]);
        assert_eq!(runners_part(Some(gone), true).tone, Some(Tone::Danger));
    }

    #[test]
    fn the_runner_count_of_the_cache_counts_while_it_is_fresh() {
        let text = r#"{"online":2,"total":3,"at":1000}"#;
        assert_eq!(
            runners_seen(text, 1000 + FRESH_SECONDS),
            Some(RunnerCount {
                online: 2,
                total: 3
            })
        );
        assert_eq!(runners_seen(text, 1000 + FRESH_SECONDS + 1), None);
        assert_eq!(runners_seen("not json", 1000), None);
    }

    #[test]
    fn a_reading_is_fresh_for_fifteen_minutes() {
        assert!(is_fresh(1000, 1000));
        assert!(is_fresh(1000, 1000 + FRESH_SECONDS));
        assert!(!is_fresh(1000, 1000 + FRESH_SECONDS + 1));
    }

    fn point(time: i64, cpu_temp_c: Option<f64>, cpu_load_pct: Option<f64>) -> SensorPoint {
        SensorPoint {
            time,
            cpu_load_pct,
            cpu_mhz: None,
            ram_used_pct: None,
            gpu_temp_c: None,
            gpu_load_pct: None,
            gpu_power_w: None,
            cpu_temp_c,
        }
    }

    #[test]
    fn the_sensors_part_keeps_a_fresh_sample_and_judges_the_processor_temperature() {
        let latest = point(400, Some(71.4), Some(30.0));
        let part = sensors_part(Some(latest), 400);
        assert_eq!(part.sample, Some(latest));
        assert_eq!(part.tone, Some(Tone::Ok));
        let tone = |temp| sensors_part(Some(point(0, Some(temp), None)), 0).tone;
        assert_eq!(tone(84.9), Some(Tone::Ok));
        assert_eq!(tone(85.0), Some(Tone::Warn));
        assert_eq!(tone(95.0), Some(Tone::Danger));
        assert_eq!(cpu_temp_tone(84.9), Tone::Ok);
        assert_eq!(cpu_temp_tone(85.0), Tone::Warn);
        assert_eq!(cpu_temp_tone(95.0), Tone::Danger);
    }

    #[test]
    fn the_sensors_part_without_a_temperature_is_not_judged() {
        let load_only = point(0, None, Some(30.0));
        let part = sensors_part(Some(load_only), 0);
        assert_eq!(part.sample, Some(load_only));
        assert_eq!(part.tone, None);
    }

    #[test]
    fn a_stale_or_missing_sensor_sample_is_dropped() {
        let sample = point(1000, Some(50.0), None);
        let fresh = sensors_part(Some(sample), 1000 + FRESH_SECONDS);
        assert_eq!(fresh.sample, Some(sample));
        let stale = sensors_part(Some(sample), 1000 + FRESH_SECONDS + 1);
        assert_eq!(stale.sample, None);
        assert_eq!(stale.tone, None);
        let none = sensors_part(None, 0);
        assert_eq!(none.sample, None);
        assert_eq!(none.tone, None);
    }

    fn weight(is_enabled: bool, level: Option<ImpactLevel>) -> StartupWeight {
        StartupWeight { is_enabled, level }
    }

    #[test]
    fn the_startup_part_counts_what_starts_and_what_weighs_much() {
        let heavy = startup_part(&[
            weight(true, Some(ImpactLevel::High)),
            weight(true, Some(ImpactLevel::Low)),
            weight(false, Some(ImpactLevel::High)),
        ]);
        assert_eq!(heavy.listed, 3);
        assert_eq!(heavy.starting, 2);
        assert_eq!(heavy.heavy, 1);
        assert_eq!(heavy.tone, Some(Tone::Warn));
        assert_eq!(startup_part(&[weight(true, None)]).tone, Some(Tone::Ok));
        assert_eq!(startup_part(&[]).tone, None);
    }

    fn updates(pending: usize, checked_at: Option<i64>, no_winget: bool) -> UpdatesStatus {
        UpdatesStatus {
            phase: UpdatesPhase::Idle,
            checked_at,
            check_failed: false,
            no_winget,
            packages: (0..pending)
                .map(|index| vitals_ipc::Package {
                    id: format!("Vendor.App{index}"),
                    name: format!("App {index}"),
                    installed: "1".to_owned(),
                    available: "2".to_owned(),
                    source: "winget".to_owned(),
                    is_open: false,
                    can_upgrade: true,
                })
                .collect(),
            current: None,
            results: Vec::new(),
        }
    }

    #[test]
    fn the_updates_part_is_a_todo_while_updates_wait() {
        let some = updates_part(&updates(3, Some(1_765_000_000), false));
        assert_eq!(some.pending, 3);
        assert_eq!(some.checked_at, Some(1_765_000_000));
        assert_eq!(some.tone, Some(Tone::Todo));
        assert_eq!(
            updates_part(&updates(0, Some(1_765_000_000), false)).tone,
            Some(Tone::Ok)
        );
        assert_eq!(updates_part(&updates(0, None, false)).tone, None);
        let missing = updates_part(&updates(0, None, true));
        assert!(missing.no_winget);
        assert_eq!(missing.tone, None);
    }

    #[test]
    fn the_updates_part_is_busy_while_it_checks() {
        let mut status = updates(0, None, false);
        assert!(!updates_part(&status).is_busy);
        status.phase = UpdatesPhase::Checking;
        assert!(updates_part(&status).is_busy);
    }

    #[test]
    fn the_network_part_reads_the_probe_with_its_tone() {
        let clean = Probe {
            avg_ms: Some(12.0),
            loss_pct: 0.0,
            jitter_ms: Some(1.5),
        };
        let part = network_part(Some(&clean));
        assert_eq!(part.internet, Some(clean));
        assert_eq!(part.tone, Some(Tone::Ok));
        let lossy = Probe {
            avg_ms: Some(40.0),
            loss_pct: 10.0,
            jitter_ms: None,
        };
        assert_eq!(network_part(Some(&lossy)).tone, Some(Tone::Warn));
        assert_eq!(probe_tone(&lossy), Tone::Warn);
        let dead = Probe {
            avg_ms: None,
            loss_pct: 100.0,
            jitter_ms: None,
        };
        assert_eq!(network_part(Some(&dead)).tone, Some(Tone::Danger));
        assert_eq!(probe_tone(&dead), Tone::Danger);
        let none = network_part(None);
        assert_eq!(none.internet, None);
        assert_eq!(none.tone, None);
    }

    fn row(id: TweakId, focus: Focus, state: TweakState) -> TweakRow {
        TweakRow {
            id,
            focus,
            rights: Rights::User,
            effect: Effect::Now,
            state,
            is_default: true,
            unmet: None,
            values: vec![ValueChange {
                name: "HKCU\\X\\Y".to_owned(),
                was: None,
                becomes: Some("1".to_owned()),
            }],
        }
    }

    #[test]
    fn the_optimize_part_counts_the_base_settings_still_to_apply() {
        let part = optimize_part(&[
            row(TweakId::FileExtensions, Focus::Base, TweakState::Done),
            row(TweakId::ClassicContextMenu, Focus::Base, TweakState::Todo),
            row(TweakId::EndTask, Focus::Base, TweakState::Todo),
            row(TweakId::GameMode, Focus::Games, TweakState::Todo),
        ]);
        assert_eq!((part.todo, part.held, part.offered), (2, 1, 3));
        assert_eq!(part.tone, Some(Tone::Todo));
        let held = optimize_part(&[row(TweakId::FileExtensions, Focus::Base, TweakState::Done)]);
        assert_eq!((held.todo, held.held, held.offered), (0, 1, 1));
        assert_eq!(held.tone, Some(Tone::Ok));
    }

    #[test]
    fn an_unmet_setting_counts_nowhere_and_one_that_is_not_default_is_only_offered() {
        let mut unmet = row(TweakId::Hags, Focus::Base, TweakState::Todo);
        unmet.unmet = Some(vitals_ipc::Condition::HagsSupported);
        let part = optimize_part(&[unmet]);
        assert_eq!((part.todo, part.held, part.offered), (0, 0, 0));
        let mut optional = row(TweakId::EndTask, Focus::Base, TweakState::Todo);
        optional.is_default = false;
        let part = optimize_part(&[optional]);
        assert_eq!((part.todo, part.held, part.offered), (0, 0, 1));
        assert_eq!(part.tone, Some(Tone::Ok));
    }

    #[test]
    fn attention_holds_warnings_and_dangers_with_the_dangers_first() {
        let tones = [
            (PartId::Errors, Some(Tone::Warn)),
            (PartId::Disks, Some(Tone::Danger)),
            (PartId::Sensors, None),
            (PartId::Startup, Some(Tone::Warn)),
            (PartId::Updates, Some(Tone::Todo)),
            (PartId::Network, Some(Tone::Ok)),
            (PartId::Optimize, Some(Tone::Todo)),
        ];
        assert_eq!(
            attention_of(&tones),
            vec![PartId::Disks, PartId::Errors, PartId::Startup]
        );
        assert_eq!(attention_of(&[]), Vec::<PartId>::new());
    }

    /// Every part but the runners in danger, so a part the list forgets shows.
    fn all_in_danger() -> Overview {
        let tone = Some(Tone::Danger);
        Overview {
            errors: Ok(ErrorsPart {
                days_without_crash: Some(0),
                has_history: true,
                crash_like: 1,
                tone,
            }),
            disks: Ok(DisksPart { volume: None, tone }),
            runners: None,
            sensors: Ok(SensorsPart { sample: None, tone }),
            startup: Ok(StartupPart {
                listed: 0,
                starting: 0,
                heavy: 0,
                tone,
            }),
            updates: Ok(UpdatesPart {
                pending: 0,
                is_busy: false,
                checked_at: None,
                no_winget: false,
                tone,
            }),
            network: Ok(NetworkPart {
                internet: None,
                tone,
            }),
            optimize: Ok(OptimizePart {
                todo: 0,
                held: 0,
                offered: 0,
                tone,
            }),
            attention: Vec::new(),
        }
    }

    #[test]
    fn every_part_reaches_the_attention_list_and_a_failed_one_does_not() {
        let with_runners = Overview {
            runners: Some(Ok(RunnersPart {
                counted: None,
                is_docker_running: true,
                tone: Some(Tone::Danger),
            })),
            ..all_in_danger()
        };
        assert_eq!(
            with_attention(with_runners).attention,
            vec![
                PartId::Errors,
                PartId::Disks,
                PartId::Runners,
                PartId::Sensors,
                PartId::Startup,
                PartId::Updates,
                PartId::Network,
                PartId::Optimize,
            ]
        );
        let failed = Overview {
            disks: Err(CommandErrorBody {
                kind: CommandErrorKind::Io,
                message: "disks stopped".to_owned(),
            }),
            ..all_in_danger()
        };
        let judged = with_attention(failed);
        assert!(judged.disks.is_err());
        assert_eq!(
            judged.attention,
            vec![
                PartId::Errors,
                PartId::Sensors,
                PartId::Startup,
                PartId::Updates,
                PartId::Network,
                PartId::Optimize,
            ]
        );
    }
}
