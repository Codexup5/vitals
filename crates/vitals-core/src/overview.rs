//! The overview: the tone of each part and the list that needs attention, decided once for the window.
//!
//! Every function is pure: the command reads the sources and hands the values here, the window draws what comes back.

use chrono::{Days, NaiveDate};
use vitals_ipc::{
    CPU_HOT_C, CPU_WARM_C, DayCounts, DayRow, DiskHealth, DisksPart, ErrorsPart, Focus, GPU_HOT_C,
    GPU_WARM_C, ImpactLevel, NetSample, NetworkPart, OptimizePart, Overview, Part, PartId, Probe,
    RunnerCount, RunnerStatus, RunnersPart, ScanResult, SensorPoint, SensorsPart, StartupPart,
    SystemVolume, Tone, TweakRow, TweakState, UpdatesPart, UpdatesPhase, UpdatesStatus, Volume,
};

use crate::alerts::DISK_MIN_GB;
use crate::trend::trend_of;
use crate::usage::usage_of;

/// The age past which a stored runner count or sensor sample is no current reading: three collector samples
pub const FRESH_SECONDS: i64 = 900;

/// The days the crash-like count looks back over, today included
pub const CRASH_DAYS: u32 = 30;

/// The days, today included, whose crash-like events still warn
pub const RECENT_DAYS: u32 = 7;

const GIB: u64 = 1024 * 1024 * 1024;

/// A count that fits the wire type; a longer list is capped, never wrapped.
fn count_of(len: usize) -> u32 {
    u32::try_from(len).unwrap_or(u32::MAX)
}

/// A reading taken at `time` still counts at `now`, both Unix seconds.
pub fn is_fresh(time: i64, now: i64) -> bool {
    now.saturating_sub(time) <= FRESH_SECONDS
}

/// The events of a day that count as a crash: the errors of the log alone do not.
fn crash_like_of(counts: &DayCounts) -> u32 {
    counts
        .crashes
        .saturating_add(counts.bsod)
        .saturating_add(counts.whea)
        .saturating_add(counts.gpu_reset)
        .saturating_add(counts.app_crashes)
}

/// The events of the days of a strip that have a record.
fn events_in<'a>(days: impl IntoIterator<Item = &'a Option<u32>>) -> u32 {
    days.into_iter()
        .flatten()
        .copied()
        .fold(0, u32::saturating_add)
}

/// The crash streak and the crash-like events of the [`CRASH_DAYS`] days that end at `today`.
///
/// `days` are the rows of that window: the caller reads them, this lays them out by day. Only a crash-like event of
/// the last [`RECENT_DAYS`] days alarms; an older one stays in the strip.
pub fn errors_part(
    days_without_crash: Option<i64>,
    has_history: bool,
    days: &[DayRow],
    today: NaiveDate,
) -> ErrorsPart {
    let strip: Vec<Option<u32>> = (0..CRASH_DAYS)
        .rev()
        .map(|back| {
            let day = today.checked_sub_days(Days::new(u64::from(back)))?;
            let text = day.format("%Y-%m-%d").to_string();
            days.iter()
                .find(|row| row.day == text)
                .map(|row| crash_like_of(&row.counts))
        })
        .collect();
    let crash_like = events_in(&strip);
    let recent = events_in(strip.iter().rev().take(RECENT_DAYS as usize));
    let tone = if !has_history {
        None
    } else if days_without_crash == Some(0) {
        Some(Tone::Danger)
    } else if recent > 0 {
        Some(Tone::Warn)
    } else {
        Some(Tone::Ok)
    };
    ErrorsPart {
        days_without_crash,
        has_history,
        crash_like,
        strip,
        recent,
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

/// The system volume with its free space, the tone of the drives and of the free space, and what fills the volume by
/// the last saved `scan`.
pub fn disks_part(
    volumes: &[Volume],
    drives: &[DiskHealth],
    system_drive: &str,
    scan: Option<&ScanResult>,
) -> DisksPart {
    let chosen = volumes
        .iter()
        .find(|volume| volume.letter.eq_ignore_ascii_case(system_drive))
        .or_else(|| volumes.first());
    let volume = chosen.map(|volume| SystemVolume {
        letter: volume.letter.clone(),
        free_bytes: volume.free_bytes,
        total_bytes: volume.total_bytes,
        used_pct: used_pct(volume.total_bytes, volume.free_bytes),
    });
    let usage = chosen.zip(scan).map(|(volume, scan)| {
        usage_of(&volume.letter, volume.total_bytes, volume.free_bytes, scan)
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
    DisksPart {
        volume,
        tone,
        is_low,
        usage,
    }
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

/// The latest sensor sample while it is fresh, with its tones, and the trend of each reading.
///
/// `samples` are those of the trend window, oldest first. The processor decides the tone of the part; the graphics
/// card raises it only when it is hot.
pub fn sensors_part(
    samples: &[SensorPoint],
    ram_total_bytes: Option<u64>,
    now: i64,
) -> SensorsPart {
    let sample = samples
        .last()
        .copied()
        .filter(|point| is_fresh(point.time, now));
    let cpu_tone = sample.and_then(|point| point.cpu_temp_c).map(cpu_temp_tone);
    let gpu_tone = sample.and_then(|point| point.gpu_temp_c).map(gpu_temp_tone);
    let tone = if gpu_tone == Some(Tone::Danger) {
        gpu_tone
    } else {
        cpu_tone
    };
    let trend = |read: fn(&SensorPoint) -> Option<f64>| {
        trend_of(samples.iter().map(|point| (point.time, read(point))), now)
    };
    SensorsPart {
        sample,
        tone,
        cpu_tone,
        gpu_tone,
        ram_total_bytes,
        cpu_temp: trend(|point| point.cpu_temp_c),
        cpu_load: trend(|point| point.cpu_load_pct),
        gpu_temp: trend(|point| point.gpu_temp_c),
        ram: trend(|point| point.ram_used_pct),
    }
}

/// The tone of a graphics card temperature in degrees Celsius.
fn gpu_temp_tone(temp_c: f64) -> Tone {
    if temp_c >= GPU_HOT_C {
        Tone::Danger
    } else if temp_c >= GPU_WARM_C {
        Tone::Warn
    } else {
        Tone::Ok
    }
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
        Some(Tone::Todo)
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

/// The last probe of the internet while it is fresh and its tone, and the trend of its round trip. `samples` are those
/// of the trend window, oldest first.
pub fn network_part(samples: &[NetSample], now: i64) -> NetworkPart {
    let latest = samples
        .last()
        .filter(|sample| is_fresh(sample.time, now))
        .map(|sample| sample.internet);
    NetworkPart {
        internet: latest,
        tone: latest.as_ref().map(probe_tone),
        trend: trend_of(
            samples
                .iter()
                .map(|sample| (sample.time, sample.internet.avg_ms)),
            now,
        ),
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
    use std::path::PathBuf;

    use vitals_ipc::{
        CommandErrorBody, CommandErrorKind, Effect, Focus, Rights, Trend, TweakId, TweakState,
        UpdatesPhase, ValueChange,
    };

    use super::*;

    const GIB: u64 = 1024 * 1024 * 1024;

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 1).unwrap()
    }

    /// The record of the day `ago` days before [`today`].
    fn row_of(ago: u64, counts: DayCounts) -> DayRow {
        let day = today().checked_sub_days(Days::new(ago)).unwrap();
        DayRow {
            day: day.format("%Y-%m-%d").to_string(),
            counts,
        }
    }

    fn day(ago: u64, crashes: u32, app_crashes: u32, errors: u32) -> DayRow {
        row_of(
            ago,
            DayCounts {
                crashes,
                app_crashes,
                errors,
                ..DayCounts::default()
            },
        )
    }

    fn errors_of(days_without_crash: Option<i64>, days: &[DayRow]) -> ErrorsPart {
        errors_part(days_without_crash, true, days, today())
    }

    #[test]
    fn a_quiet_month_with_many_errors_is_ok() {
        let part = errors_of(Some(12), &[day(0, 0, 0, 40)]);
        assert_eq!(part.crash_like, 0);
        assert_eq!(part.days_without_crash, Some(12));
        assert!(part.has_history);
        assert_eq!(part.tone, Some(Tone::Ok));
    }

    #[test]
    fn crash_like_events_make_a_warning_and_a_crash_today_a_danger() {
        let noisy = errors_of(Some(3), &[day(3, 2, 1, 0), day(4, 0, 4, 0)]);
        assert_eq!((noisy.crash_like, noisy.recent), (7, 7));
        assert_eq!(noisy.tone, Some(Tone::Warn));
        let crashed = errors_of(Some(0), &[day(0, 1, 0, 0)]);
        assert_eq!((crashed.crash_like, crashed.recent), (1, 1));
        assert_eq!(crashed.tone, Some(Tone::Danger));
    }

    #[test]
    fn an_event_six_days_old_warns_and_one_seven_days_old_does_not() {
        let recent = errors_of(Some(6), &[day(6, 1, 0, 0)]);
        assert_eq!(recent.recent, 1);
        assert_eq!(recent.tone, Some(Tone::Warn));
        let older = errors_of(Some(7), &[day(7, 1, 0, 0)]);
        assert_eq!((older.crash_like, older.recent), (1, 0));
        assert_eq!(older.tone, Some(Tone::Ok));
    }

    #[test]
    fn the_strip_holds_thirty_days_oldest_first_with_none_for_a_day_without_a_record() {
        let part = errors_of(
            Some(0),
            &[
                day(30, 9, 0, 0),
                day(29, 1, 1, 0),
                day(1, 0, 0, 5),
                day(0, 3, 0, 0),
            ],
        );
        let mut expected = vec![None; 30];
        expected[0] = Some(2);
        expected[28] = Some(0);
        expected[29] = Some(3);
        assert_eq!(part.strip, expected);
        assert_eq!((part.crash_like, part.recent), (5, 3));
    }

    #[test]
    fn only_the_crash_like_kinds_count() {
        let counted = row_of(
            0,
            DayCounts {
                bsod: 1,
                whea: 1,
                gpu_reset: 1,
                ..DayCounts::default()
            },
        );
        assert_eq!(errors_of(Some(5), &[counted]).crash_like, 3);
        let ignored = row_of(
            0,
            DayCounts {
                nv_container: 5,
                iommu: 5,
                errors: 5,
                ..DayCounts::default()
            },
        );
        let part = errors_of(Some(5), &[ignored]);
        assert_eq!(part.crash_like, 0);
        assert_eq!(part.tone, Some(Tone::Ok));
    }

    #[test]
    fn errors_without_a_count_are_fine_and_without_history_are_not_judged() {
        let counted_later = errors_of(None, &[]);
        assert_eq!(counted_later.days_without_crash, None);
        assert_eq!(counted_later.tone, Some(Tone::Ok));
        let fresh = errors_part(None, false, &[], today());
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
            None,
        );
        let volume = part.volume.expect("the system volume");
        assert_eq!(volume.letter, "C");
        assert_eq!(volume.free_bytes, 50 * GIB);
        assert_eq!(volume.total_bytes, 200 * GIB);
        assert_eq!(volume.used_pct, 75);
        assert_eq!(part.tone, Some(Tone::Ok));
        assert_eq!(part.usage, None);
    }

    #[test]
    fn a_saved_scan_shares_out_the_system_volume() {
        let scan = ScanResult {
            finished_at: 1_700_000_000,
            home: PathBuf::from(r"C:\Users\someone"),
            total_bytes: 0,
            files: 0,
            links: 0,
            unreadable: 0,
            tiles: Vec::new(),
            candidates: Vec::new(),
        };
        let volumes = [volume("C", 200 * GIB, 50 * GIB)];
        let usage = disks_part(&volumes, &[], "C", Some(&scan))
            .usage
            .expect("the shares");
        assert_eq!(usage.system_bytes, 150 * GIB);
        assert_eq!(usage.scanned_at, 1_700_000_000);
        assert_eq!(disks_part(&[], &[], "C", Some(&scan)).usage, None);
    }

    #[test]
    fn the_volume_is_low_under_the_limit() {
        let is_low = |free_gib: u64| {
            let volumes = [volume("C", 200 * GIB, free_gib * GIB)];
            disks_part(&volumes, &[DiskHealth::Unhealthy], "C", None).is_low
        };
        assert!(is_low(49));
        assert!(!is_low(50));
        assert!(!disks_part(&[], &[], "C", None).is_low);
    }

    #[test]
    fn the_disks_part_falls_back_to_the_first_volume_and_has_none_without_any() {
        let part = disks_part(&[volume("D", 100 * GIB, 90 * GIB)], &[], "C", None);
        let volume = part.volume.expect("the first volume");
        assert_eq!(volume.letter, "D");
        assert_eq!(volume.used_pct, 10);
        assert_eq!(part.tone, None);
        let empty = disks_part(&[], &[DiskHealth::Healthy], "C", None);
        assert_eq!(empty.volume, None);
        assert_eq!(empty.tone, None);
    }

    #[test]
    fn the_disks_tone_is_the_worst_drive() {
        let tone = |healths: &[DiskHealth]| {
            disks_part(&[volume("C", 200 * GIB, 100 * GIB)], healths, "C", None).tone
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
            disks_part(&[volume("C", total, free)], &[], "C", None)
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
            let volumes = [volume("C", 200 * GIB, free_gib * GIB)];
            disks_part(&volumes, healths, "C", None).tone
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
        let part = sensors_part(&[latest], Some(64 * GIB), 400);
        assert_eq!(part.sample, Some(latest));
        assert_eq!(part.tone, Some(Tone::Ok));
        assert_eq!((part.cpu_tone, part.gpu_tone), (Some(Tone::Ok), None));
        assert_eq!(part.ram_total_bytes, Some(64 * GIB));
        let tone = |temp| sensors_part(&[point(0, Some(temp), None)], None, 0).tone;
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
        let part = sensors_part(&[load_only], None, 0);
        assert_eq!(part.sample, Some(load_only));
        assert_eq!(part.tone, None);
        assert_eq!(part.cpu_tone, None);
    }

    #[test]
    fn the_card_has_its_own_tone_and_raises_the_part_only_when_hot() {
        let part = |gpu_temp_c| {
            let sample = SensorPoint {
                gpu_temp_c: Some(gpu_temp_c),
                ..point(0, Some(60.0), None)
            };
            sensors_part(&[sample], None, 0)
        };
        let tones = |gpu_temp_c| {
            let part = part(gpu_temp_c);
            (part.tone, part.gpu_tone)
        };
        assert_eq!(tones(79.9), (Some(Tone::Ok), Some(Tone::Ok)));
        assert_eq!(tones(84.0), (Some(Tone::Ok), Some(Tone::Warn)));
        assert_eq!(tones(90.0), (Some(Tone::Danger), Some(Tone::Danger)));
        assert_eq!(part(90.0).cpu_tone, Some(Tone::Ok));
    }

    #[test]
    fn a_stale_or_missing_sensor_sample_is_dropped() {
        let sample = SensorPoint {
            gpu_temp_c: Some(95.0),
            ..point(1000, Some(50.0), None)
        };
        let fresh = sensors_part(&[sample], None, 1000 + FRESH_SECONDS);
        assert_eq!(fresh.sample, Some(sample));
        let stale = sensors_part(&[sample], None, 1000 + FRESH_SECONDS + 1);
        assert_eq!(stale.sample, None);
        assert_eq!(
            (stale.tone, stale.cpu_tone, stale.gpu_tone),
            (None, None, None)
        );
        let none = sensors_part(&[], None, 0);
        assert_eq!(none.sample, None);
        assert_eq!(none.tone, None);
    }

    #[test]
    fn the_sensor_trends_end_with_the_newest_readings() {
        let older = point(0, Some(50.0), Some(10.0));
        let newest = SensorPoint {
            gpu_temp_c: Some(55.0),
            ram_used_pct: Some(41.0),
            ..point(300, Some(60.0), Some(20.0))
        };
        let part = sensors_part(&[older, newest], None, 300);
        let last_two = |trend: &Trend| trend.slots.iter().rev().take(2).copied().collect();
        let read: [Vec<Option<f64>>; 4] = [
            last_two(&part.cpu_temp),
            last_two(&part.cpu_load),
            last_two(&part.gpu_temp),
            last_two(&part.ram),
        ];
        assert_eq!(
            read,
            [
                vec![Some(60.0), Some(50.0)],
                vec![Some(20.0), Some(10.0)],
                vec![Some(55.0), None],
                vec![Some(41.0), None],
            ]
        );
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
        assert_eq!(heavy.tone, Some(Tone::Todo));
        assert_eq!(startup_part(&[weight(true, None)]).tone, Some(Tone::Ok));
        assert_eq!(startup_part(&[]).tone, None);
    }

    #[test]
    fn heavy_programs_are_something_to_do_and_stay_off_the_attention_list() {
        let part = startup_part(&[weight(true, Some(ImpactLevel::High))]);
        assert_eq!(part.tone, Some(Tone::Todo));
        assert_eq!(
            attention_of(&[(PartId::Startup, part.tone)]),
            Vec::<PartId>::new()
        );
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
        let of = |internet| {
            let sample = NetSample {
                time: 0,
                gateway: None,
                internet,
            };
            network_part(&[sample], 0)
        };
        let part = of(clean);
        assert_eq!(part.internet, Some(clean));
        assert_eq!(part.tone, Some(Tone::Ok));
        assert_eq!(part.trend.slots.last(), Some(&Some(12.0)));
        let lossy = Probe {
            avg_ms: Some(40.0),
            loss_pct: 10.0,
            jitter_ms: None,
        };
        assert_eq!(of(lossy).tone, Some(Tone::Warn));
        assert_eq!(probe_tone(&lossy), Tone::Warn);
        let dead = Probe {
            avg_ms: None,
            loss_pct: 100.0,
            jitter_ms: None,
        };
        assert_eq!(of(dead).tone, Some(Tone::Danger));
        assert_eq!(probe_tone(&dead), Tone::Danger);
        let old = NetSample {
            time: 0,
            gateway: None,
            internet: dead,
        };
        assert!(network_part(&[old], FRESH_SECONDS).internet.is_some());
        let stale = network_part(&[old], FRESH_SECONDS + 1);
        assert_eq!((stale.internet, stale.tone), (None, None));
        let none = network_part(&[], 0);
        assert_eq!(none.internet, None);
        assert_eq!(none.tone, None);
        assert!(none.trend.slots.iter().all(Option::is_none));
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
        let trend = Trend { slots: Vec::new() };
        Overview {
            errors: Ok(ErrorsPart {
                days_without_crash: Some(0),
                has_history: true,
                crash_like: 1,
                strip: Vec::new(),
                recent: 1,
                tone,
            }),
            disks: Ok(DisksPart {
                volume: None,
                tone,
                is_low: false,
                usage: None,
            }),
            runners: None,
            sensors: Ok(SensorsPart {
                sample: None,
                tone,
                cpu_tone: tone,
                gpu_tone: None,
                ram_total_bytes: None,
                cpu_temp: trend.clone(),
                cpu_load: trend.clone(),
                gpu_temp: trend.clone(),
                ram: trend.clone(),
            }),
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
                trend,
            }),
            optimize: Ok(OptimizePart {
                todo: 0,
                held: 0,
                offered: 0,
                tone,
            }),
            attention: Vec::new(),
            checked_at: 0,
            uptime_seconds: 0,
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
