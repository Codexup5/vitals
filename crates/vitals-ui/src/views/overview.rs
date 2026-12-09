//! The overview as data: one tile per module, each built from the answer of the command its section already calls,
//! and the screen over the tiles. No markup here; `ui::overview` draws these.
//!
//! A tile reuses the helpers and thresholds of its section, so no threshold is invented here.

use vitals_ipc::ImpactLevel;
use vitals_ipc::{
    DiskHealth, DisksOverview, DockerState, Focus, HealthOverview, NetworkOverview,
    OptimizeOverview, RunnerStatus, RunnersOverview, SensorsLive, StartupOverview, TweakState,
    UpdatesStatus, Volume,
};

use crate::format;
use crate::i18n::Locale;
use crate::modules::Module;
use crate::views::disks::Tone;
use crate::views::errors::{CHART_KINDS, value_of};
use crate::views::network::{probe_hint, probe_tone, probe_value};
use crate::views::optimize::default_checks;
use crate::views::runners::{RunnersView, runners_view};
use crate::views::sensors::{celsius, cpu_tone, percent};
use crate::views::updates::{UpdatesView, updates_view};

/// What a tile shows once its command answered
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileReady {
    pub reading: String,
    pub hint: String,
    /// The tone and the word of its pill: a tone is never colour alone
    pub tone: Option<(Tone, &'static str)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TileView {
    Loading,
    Error(&'static str),
    Empty,
    Ready(TileReady),
}

/// A tile of the overview with the module it opens
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileCard {
    pub module: Module,
    pub view: TileView,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OverviewView {
    Loading,
    Error(&'static str),
    /// Some tiles failed: the banner says how many, the failed tiles say so themselves
    Partial {
        tiles: Vec<TileCard>,
        failed: usize,
        message: String,
    },
    Ready(Vec<TileCard>),
}

/// The word of the pill of a tone; an accent is a thing to do, so it asks for attention too.
pub const fn tone_word(tone: Tone, locale: Locale) -> &'static str {
    let texts = &locale.texts().overview;
    match tone {
        Tone::Ok => texts.tone_ok,
        Tone::Warn | Tone::Accent => texts.tone_warn,
        Tone::Danger => texts.tone_danger,
    }
}

fn ready(reading: String, hint: String, tone: Option<Tone>, locale: Locale) -> TileView {
    TileView::Ready(TileReady {
        reading,
        hint,
        tone: tone.map(|tone| (tone, tone_word(tone, locale))),
    })
}

/// The answer of a command, or the tile that stands for the lack of it.
fn answered<'a, T>(answer: Option<Result<&'a T, &'static str>>) -> Result<&'a T, TileView> {
    match answer {
        None => Err(TileView::Loading),
        Some(Err(message)) => Err(TileView::Error(message)),
        Some(Ok(value)) => Ok(value),
    }
}

/// Days without a crash; the tone follows the crash-like events of the 30 days.
pub fn errors_tile(
    answer: Option<Result<&HealthOverview, &'static str>>,
    locale: Locale,
) -> TileView {
    let overview = match answered(answer) {
        Ok(overview) => overview,
        Err(tile) => return tile,
    };
    if overview.first_day.is_none() {
        return TileView::Empty;
    }
    let recent: u32 = overview
        .days
        .iter()
        .flat_map(|row| CHART_KINDS.iter().map(move |kind| value_of(row, *kind)))
        .sum();
    let days = overview.summary.days_without_crash;
    let tone = if days == Some(0) {
        Tone::Danger
    } else if recent > 0 {
        Tone::Warn
    } else {
        Tone::Ok
    };
    ready(
        days.map_or_else(
            || locale.texts().common.missing.to_owned(),
            |days| days.to_string(),
        ),
        (locale.texts().overview.errors_hint)(recent),
        Some(tone),
        locale,
    )
}

/// The share of a volume that is used, rounded, from 0 to 100.
fn used_percent(volume: &Volume) -> u8 {
    if volume.total_bytes == 0 {
        return 0;
    }
    let used = u128::from(volume.total_bytes.saturating_sub(volume.free_bytes));
    let total = u128::from(volume.total_bytes);
    u8::try_from((used * 100 + total / 2) / total).map_or(100, |share| share.min(100))
}

/// The tone of the worst drive: only drives that all say healthy are fine.
fn drives_tone(overview: &DisksOverview) -> Option<Tone> {
    let has = |health| {
        overview
            .physical_disks
            .iter()
            .any(|drive| drive.health == health)
    };
    if has(DiskHealth::Unhealthy) {
        Some(Tone::Danger)
    } else if has(DiskHealth::Warning) {
        Some(Tone::Warn)
    } else if !overview.physical_disks.is_empty()
        && overview
            .physical_disks
            .iter()
            .all(|drive| drive.health == DiskHealth::Healthy)
    {
        Some(Tone::Ok)
    } else {
        None
    }
}

/// The free space of the system volume, or of the first one when the PC has no such letter.
pub fn disks_tile(
    answer: Option<Result<&DisksOverview, &'static str>>,
    system_drive: &str,
    locale: Locale,
) -> TileView {
    let overview = match answered(answer) {
        Ok(overview) => overview,
        Err(tile) => return tile,
    };
    let Some(volume) = overview
        .volumes
        .iter()
        .find(|volume| volume.letter == system_drive)
        .or_else(|| overview.volumes.first())
    else {
        return TileView::Empty;
    };
    ready(
        format::bytes(volume.free_bytes, locale),
        (locale.texts().overview.disks_hint)(used_percent(volume)),
        drives_tone(overview),
        locale,
    )
}

/// The runners online of all of them; the hint is the Docker line of the runners section.
pub fn runners_tile(
    answer: Option<Result<&RunnersOverview, &'static str>>,
    locale: Locale,
) -> TileView {
    let overview = match answered(answer) {
        Ok(overview) => overview,
        Err(tile) => return tile,
    };
    if overview.runners.is_empty() && overview.docker == DockerState::Missing {
        return TileView::Empty;
    }
    let total = overview.runners.len();
    let online = overview
        .runners
        .iter()
        .filter(|runner| runner.status == Some(RunnerStatus::Online))
        .count();
    let tone = if total == 0 {
        None
    } else if online == total {
        Some(Tone::Ok)
    } else if online == 0 {
        Some(Tone::Danger)
    } else {
        Some(Tone::Warn)
    };
    let hint = match runners_view(Some(Ok(overview)), locale) {
        RunnersView::Ready(ready) => ready.docker_label,
        RunnersView::Loading | RunnersView::Error(_) => locale.texts().common.missing.to_owned(),
    };
    ready(format!("{online}/{total}"), hint, tone, locale)
}

/// The processor temperature, or its load when the PC gives no temperature; the hint is the card or the memory.
pub fn sensors_tile(
    answer: Option<Result<&SensorsLive, &'static str>>,
    locale: Locale,
) -> TileView {
    let live = match answered(answer) {
        Ok(live) => live,
        Err(tile) => return tile,
    };
    let Some(reading) = live.reading.as_ref() else {
        return TileView::Empty;
    };
    let texts = &locale.texts().overview;
    let missing = locale.texts().common.missing;
    let (value, tone) = match (reading.cpu.temp_c, reading.cpu.load_pct) {
        (Some(temp), _) => (celsius(temp), Some(cpu_tone(temp))),
        (None, Some(load)) => (percent(load), None),
        (None, None) => (missing.to_owned(), None),
    };
    let hint = reading
        .gpus
        .first()
        .and_then(|gpu| gpu.temp_c)
        .map(|temp| (texts.sensors_gpu_hint)(&celsius(temp)))
        .or_else(|| {
            reading
                .ram_used_bytes
                .map(|used| (texts.sensors_ram_hint)(&format::bytes(used, locale)))
        })
        .unwrap_or_else(|| missing.to_owned());
    ready(value, hint, tone, locale)
}

/// The programs that start with Windows, and how many of them weigh much.
pub fn startup_tile(
    answer: Option<Result<&StartupOverview, &'static str>>,
    locale: Locale,
) -> TileView {
    let overview = match answered(answer) {
        Ok(overview) => overview,
        Err(tile) => return tile,
    };
    if overview.entries.is_empty() {
        return TileView::Empty;
    }
    let starting = overview
        .entries
        .iter()
        .filter(|entry| entry.is_enabled)
        .count();
    let heavy = overview
        .entries
        .iter()
        .filter(|entry| {
            entry.is_enabled
                && entry
                    .impact
                    .is_some_and(|impact| impact.level == ImpactLevel::High)
        })
        .count();
    ready(
        starting.to_string(),
        (locale.texts().overview.startup_hint)(heavy),
        Some(if heavy > 0 { Tone::Warn } else { Tone::Ok }),
        locale,
    )
}

/// The packages with an update; the hint is the status line of the updates section.
pub fn updates_tile(
    answer: Option<Result<&UpdatesStatus, &'static str>>,
    locale: Locale,
) -> TileView {
    let status = match answered(answer) {
        Ok(status) => status,
        Err(tile) => return tile,
    };
    let hint = match updates_view(Some(Ok(status)), locale) {
        UpdatesView::Ready { status_label, .. } => status_label,
        UpdatesView::NoWinget => return TileView::Empty,
        UpdatesView::Loading | UpdatesView::Error(_) => locale.texts().common.missing.to_owned(),
    };
    let count = status.packages.len();
    let tone = if count > 0 {
        Some(Tone::Warn)
    } else if status.checked_at.is_some() {
        Some(Tone::Ok)
    } else {
        None
    };
    ready(count.to_string(), hint, tone, locale)
}

/// The latency of the last sample to the internet, with its loss and jitter.
pub fn network_tile(
    answer: Option<Result<&NetworkOverview, &'static str>>,
    locale: Locale,
) -> TileView {
    let overview = match answered(answer) {
        Ok(overview) => overview,
        Err(tile) => return tile,
    };
    let Some(sample) = overview.samples.last() else {
        return TileView::Empty;
    };
    ready(
        probe_value(Some(&sample.internet), locale),
        probe_hint(&sample.internet, locale),
        Some(probe_tone(&sample.internet)),
        locale,
    )
}

/// The base settings still to apply, and how many of the offered ones already hold.
pub fn optimize_tile(
    answer: Option<Result<&OptimizeOverview, &'static str>>,
    locale: Locale,
) -> TileView {
    let overview = match answered(answer) {
        Ok(overview) => overview,
        Err(tile) => return tile,
    };
    let todo = default_checks(overview, &[]).len();
    let offered = overview
        .rows
        .iter()
        .filter(|row| row.focus == Focus::Base && row.unmet.is_none());
    let total = offered.clone().count();
    let held = offered.filter(|row| row.state == TweakState::Done).count();
    ready(
        todo.to_string(),
        (locale.texts().overview.optimize_hint)(held, total),
        Some(if todo > 0 { Tone::Accent } else { Tone::Ok }),
        locale,
    )
}

/// The screen over the tiles, in the order given. The runners tile is dropped when the PC has no runners, and kept
/// while that is not known, as the side nav does.
pub fn overview_view(
    tiles: Vec<(Module, TileView)>,
    runners_present: Option<bool>,
    locale: Locale,
) -> OverviewView {
    let tiles: Vec<TileCard> = tiles
        .into_iter()
        .filter(|(module, _)| !(*module == Module::Runners && runners_present == Some(false)))
        .map(|(module, view)| TileCard { module, view })
        .collect();
    if tiles.iter().all(|tile| tile.view == TileView::Loading) {
        return OverviewView::Loading;
    }
    let failures: Vec<&'static str> = tiles
        .iter()
        .filter_map(|tile| match tile.view {
            TileView::Error(message) => Some(message),
            _ => None,
        })
        .collect();
    let failed = failures.len();
    if failed == tiles.len() {
        return OverviewView::Error(failures[0]);
    }
    if failed > 0 {
        return OverviewView::Partial {
            tiles,
            failed,
            message: (locale.texts().overview.partial)(failed),
        };
    }
    OverviewView::Ready(tiles)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use vitals_ipc::{
        Adapter, Container, CpuReading, DayCounts, DayRow, GithubAccess, GpuReading, HardwareFacts,
        HealthSummary, NetSample, PhysicalDisk, Probe, Rights, Runner, SensorReading,
        SignatureState, StartupEntry, StartupImpact, StartupSource, TweakId, TweakRow,
        UpdatesPhase, ValueChange,
    };
    use vitals_ipc::{CpuVendor, Effect};

    use super::*;

    const EN: Locale = Locale::En;

    fn tile(view: &TileView) -> &TileReady {
        match view {
            TileView::Ready(ready) => ready,
            other => panic!("not ready: {other:?}"),
        }
    }

    fn tone_of(view: &TileView) -> Option<Tone> {
        tile(view).tone.map(|(tone, _)| tone)
    }

    fn day(day: &str, crashes: u32, app_crashes: u32, errors: u32) -> DayRow {
        DayRow {
            day: day.to_owned(),
            counts: DayCounts {
                crashes,
                app_crashes,
                errors,
                ..DayCounts::default()
            },
        }
    }

    fn health(days_without_crash: Option<i64>, days: Vec<DayRow>) -> HealthOverview {
        HealthOverview {
            summary: HealthSummary {
                days_without_crash,
                system_drive_free_gb: None,
            },
            first_day: Some("2026-09-28".to_owned()),
            days,
            months: Vec::new(),
        }
    }

    #[test]
    fn the_errors_tile_counts_the_days_and_the_events() {
        let quiet = health(Some(12), vec![day("2026-12-01", 0, 0, 40)]);
        let view = errors_tile(Some(Ok(&quiet)), EN);
        assert_eq!(tile(&view).reading, "12");
        assert_eq!(tile(&view).hint, "Crash-like events in 30 days: 0");
        assert_eq!(tone_of(&view), Some(Tone::Ok));
        assert_eq!(tile(&view).tone.map(|tone| tone.1), Some("OK"));

        let noisy = health(
            Some(3),
            vec![day("2026-12-01", 2, 1, 0), day("2026-12-02", 0, 4, 0)],
        );
        let view = errors_tile(Some(Ok(&noisy)), EN);
        assert_eq!(tile(&view).hint, "Crash-like events in 30 days: 7");
        assert_eq!(tone_of(&view), Some(Tone::Warn));
        assert_eq!(tile(&view).tone.map(|tone| tone.1), Some("Attention"));

        let today = health(Some(0), vec![day("2026-12-07", 1, 0, 0)]);
        let view = errors_tile(Some(Ok(&today)), EN);
        assert_eq!(tone_of(&view), Some(Tone::Danger));
        assert_eq!(tile(&view).tone.map(|tone| tone.1), Some("Problem"));
    }

    #[test]
    fn the_errors_tile_without_a_count_reads_a_dash_and_without_history_is_empty() {
        let none = health(None, Vec::new());
        assert_eq!(tile(&errors_tile(Some(Ok(&none)), EN)).reading, "—");
        let mut fresh = health(None, Vec::new());
        fresh.first_day = None;
        assert_eq!(errors_tile(Some(Ok(&fresh)), EN), TileView::Empty);
    }

    fn volume(letter: &str, total: u64, free: u64) -> Volume {
        Volume {
            letter: letter.to_owned(),
            label: String::new(),
            total_bytes: total,
            free_bytes: free,
        }
    }

    fn drive(health: DiskHealth) -> PhysicalDisk {
        PhysicalDisk {
            name: "Disk".to_owned(),
            media: "SSD".to_owned(),
            size_bytes: 0,
            health,
            temperature_c: None,
            wear_percent: None,
            power_on_hours: None,
        }
    }

    fn disks(volumes: Vec<Volume>, healths: &[DiskHealth]) -> DisksOverview {
        DisksOverview {
            volumes,
            physical_disks: healths.iter().copied().map(drive).collect(),
            scan: None,
        }
    }

    const GIB: u64 = 1024 * 1024 * 1024;

    #[test]
    fn the_disks_tile_reads_the_system_volume() {
        let overview = disks(
            vec![
                volume("D", 100 * GIB, 90 * GIB),
                volume("C", 200 * GIB, 50 * GIB),
            ],
            &[DiskHealth::Healthy],
        );
        let view = disks_tile(Some(Ok(&overview)), "C", EN);
        assert_eq!(tile(&view).reading, "50.0 GB");
        assert_eq!(tile(&view).hint, "Used 75 %");
        assert_eq!(tone_of(&view), Some(Tone::Ok));
    }

    #[test]
    fn the_disks_tile_falls_back_to_the_first_volume_and_is_empty_without_any() {
        let overview = disks(vec![volume("D", 100 * GIB, 90 * GIB)], &[]);
        let view = disks_tile(Some(Ok(&overview)), "C", EN);
        assert_eq!(tile(&view).hint, "Used 10 %");
        assert_eq!(tone_of(&view), None);
        let empty = disks(Vec::new(), &[DiskHealth::Healthy]);
        assert_eq!(disks_tile(Some(Ok(&empty)), "C", EN), TileView::Empty);
    }

    #[test]
    fn the_disks_tone_is_the_worst_drive() {
        let tone = |healths: &[DiskHealth]| {
            let overview = disks(vec![volume("C", 100, 50)], healths);
            tone_of(&disks_tile(Some(Ok(&overview)), "C", EN))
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
        assert_eq!(used_percent(&volume("C", 3, 2)), 33);
        assert_eq!(used_percent(&volume("C", 3, 1)), 67);
        assert_eq!(used_percent(&volume("C", 0, 0)), 0);
        assert_eq!(used_percent(&volume("C", 10, 20)), 0);
    }

    fn runner(status: Option<RunnerStatus>) -> Runner {
        Runner {
            name: "runner".to_owned(),
            repo: "owner/repo".to_owned(),
            status,
            is_busy: false,
            labels: Vec::new(),
            folder: None,
            is_listening: None,
        }
    }

    fn runners(statuses: &[Option<RunnerStatus>], docker: DockerState) -> RunnersOverview {
        RunnersOverview {
            runners: statuses.iter().copied().map(runner).collect(),
            github: GithubAccess::Ok,
            docker,
            containers: if docker == DockerState::Running {
                vec![Container {
                    name: "db".to_owned(),
                    image: "postgres".to_owned(),
                    state: "running".to_owned(),
                    status: "Up".to_owned(),
                    project: None,
                }]
            } else {
                Vec::new()
            },
        }
    }

    #[test]
    fn the_runners_tile_counts_the_online_and_takes_the_docker_line() {
        let online = Some(RunnerStatus::Online);
        let offline = Some(RunnerStatus::Offline);
        let case = |statuses: &[Option<RunnerStatus>]| {
            let overview = runners(statuses, DockerState::Running);
            runners_tile(Some(Ok(&overview)), EN)
        };
        let all = case(&[online, online]);
        assert_eq!(tile(&all).reading, "2/2");
        assert_eq!(tone_of(&all), Some(Tone::Ok));
        assert_eq!(tile(&all).hint, (EN.texts().runners.docker_running)(1, 1));
        assert_eq!(tone_of(&case(&[online, offline])), Some(Tone::Warn));
        assert_eq!(tone_of(&case(&[offline, None])), Some(Tone::Danger));
        let none = case(&[]);
        assert_eq!(tile(&none).reading, "0/0");
        assert_eq!(tone_of(&none), None);
    }

    #[test]
    fn the_runners_tile_is_empty_without_runners_and_docker() {
        let overview = runners(&[], DockerState::Missing);
        assert_eq!(runners_tile(Some(Ok(&overview)), EN), TileView::Empty);
        let stopped = runners(&[], DockerState::Stopped);
        let view = runners_tile(Some(Ok(&stopped)), EN);
        assert_eq!(tile(&view).hint, EN.texts().runners.docker_stopped);
    }

    fn reading(cpu: CpuReading, gpus: Vec<GpuReading>, ram: Option<u64>) -> SensorsLive {
        SensorsLive {
            reading: Some(SensorReading {
                time: 0,
                cpu,
                ram_used_bytes: ram,
                ram_total_bytes: None,
                gpus,
                fans: Vec::new(),
                has_lhm: true,
            }),
            points: Vec::new(),
        }
    }

    fn cpu(temp_c: Option<f64>, load_pct: Option<f64>) -> CpuReading {
        CpuReading {
            name: None,
            load_pct,
            mhz: None,
            base_mhz: None,
            temp_c,
            power_w: None,
        }
    }

    fn gpu(temp_c: Option<f64>) -> GpuReading {
        GpuReading {
            name: "GPU".to_owned(),
            temp_c,
            load_pct: None,
            power_w: None,
            power_limit_w: None,
            fan_pct: None,
            core_mhz: None,
            memory_mhz: None,
            vram_used_mb: None,
            vram_total_mb: None,
        }
    }

    #[test]
    fn the_sensors_tile_reads_the_temperature_with_the_tone_of_the_section() {
        let live = reading(
            cpu(Some(71.4), Some(30.0)),
            vec![gpu(Some(55.0))],
            Some(2 * GIB),
        );
        let view = sensors_tile(Some(Ok(&live)), EN);
        assert_eq!(tile(&view).reading, "71 °C");
        assert_eq!(tile(&view).hint, "GPU 55 °C");
        assert_eq!(tone_of(&view), Some(Tone::Ok));
        let hot = reading(cpu(Some(85.0), None), Vec::new(), None);
        assert_eq!(tone_of(&sensors_tile(Some(Ok(&hot)), EN)), Some(Tone::Warn));
        let limit = reading(cpu(Some(95.0), None), Vec::new(), None);
        assert_eq!(
            tone_of(&sensors_tile(Some(Ok(&limit)), EN)),
            Some(Tone::Danger)
        );
    }

    #[test]
    fn the_sensors_tile_reads_the_load_and_the_memory_without_a_temperature() {
        let live = reading(cpu(None, Some(30.0)), vec![gpu(None)], Some(2 * GIB));
        let view = sensors_tile(Some(Ok(&live)), EN);
        assert_eq!(tile(&view).reading, "30 %");
        assert_eq!(tile(&view).hint, "RAM used 2.0 GB");
        assert_eq!(tone_of(&view), None);
        let nothing = reading(cpu(None, None), Vec::new(), None);
        let view = sensors_tile(Some(Ok(&nothing)), EN);
        assert_eq!(tile(&view).reading, "—");
        assert_eq!(tile(&view).hint, "—");
    }

    #[test]
    fn the_sensors_tile_is_empty_before_the_first_reading() {
        let live = SensorsLive {
            reading: None,
            points: Vec::new(),
        };
        assert_eq!(sensors_tile(Some(Ok(&live)), EN), TileView::Empty);
    }

    fn entry(is_enabled: bool, level: Option<ImpactLevel>) -> StartupEntry {
        StartupEntry {
            source: StartupSource::UserRun,
            name: "App".to_owned(),
            command: String::new(),
            image: Some(PathBuf::from("C:\\App.exe")),
            is_enabled,
            disabled_at: None,
            signature: SignatureState::Valid,
            signer: None,
            company: None,
            is_protected: false,
            impact: level.map(|level| StartupImpact {
                level,
                cpu_ms: 0,
                disk_bytes: 0,
                boots: 1,
            }),
        }
    }

    fn startup(entries: Vec<StartupEntry>) -> StartupOverview {
        StartupOverview {
            entries,
            measured_boots: 3,
        }
    }

    #[test]
    fn the_startup_tile_counts_what_starts_and_what_weighs_much() {
        let heavy = startup(vec![
            entry(true, Some(ImpactLevel::High)),
            entry(true, Some(ImpactLevel::Low)),
            entry(false, Some(ImpactLevel::High)),
        ]);
        let view = startup_tile(Some(Ok(&heavy)), EN);
        assert_eq!(tile(&view).reading, "2");
        assert_eq!(tile(&view).hint, "1 with high impact");
        assert_eq!(tone_of(&view), Some(Tone::Warn));
        let light = startup(vec![entry(true, None)]);
        assert_eq!(tone_of(&startup_tile(Some(Ok(&light)), EN)), Some(Tone::Ok));
        assert_eq!(
            startup_tile(Some(Ok(&startup(Vec::new()))), EN),
            TileView::Empty
        );
    }

    fn updates(count: usize, checked_at: Option<i64>, no_winget: bool) -> UpdatesStatus {
        UpdatesStatus {
            phase: UpdatesPhase::Idle,
            checked_at,
            check_failed: false,
            no_winget,
            packages: (0..count)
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
    fn the_updates_tile_counts_the_packages_and_says_when_it_checked() {
        let some = updates(3, Some(1_765_000_000), false);
        let view = updates_tile(Some(Ok(&some)), EN);
        assert_eq!(tile(&view).reading, "3");
        assert!(tile(&view).hint.starts_with("Checked "));
        assert_eq!(tone_of(&view), Some(Tone::Warn));
        let current = updates(0, Some(1_765_000_000), false);
        assert_eq!(
            tone_of(&updates_tile(Some(Ok(&current)), EN)),
            Some(Tone::Ok)
        );
        let never = updates(0, None, false);
        let view = updates_tile(Some(Ok(&never)), EN);
        assert_eq!(tile(&view).hint, EN.texts().updates.never_checked);
        assert_eq!(tone_of(&view), None);
        let missing = updates(0, None, true);
        assert_eq!(updates_tile(Some(Ok(&missing)), EN), TileView::Empty);
    }

    fn network(internet: Probe) -> NetworkOverview {
        NetworkOverview {
            adapters: Vec::<Adapter>::new(),
            samples: vec![NetSample {
                time: 0,
                gateway: None,
                internet,
            }],
            internet_host: "1.1.1.1".to_owned(),
        }
    }

    #[test]
    fn the_network_tile_reads_the_last_sample_with_the_probe_tone() {
        let clean = network(Probe {
            avg_ms: Some(12.0),
            loss_pct: 0.0,
            jitter_ms: Some(1.5),
        });
        let view = network_tile(Some(Ok(&clean)), EN);
        assert_eq!(tile(&view).reading, "12.0 ms");
        assert_eq!(tile(&view).hint, "loss 0 % · jitter 1.5 ms");
        assert_eq!(tone_of(&view), Some(Tone::Ok));
        let lossy = network(Probe {
            avg_ms: Some(40.0),
            loss_pct: 10.0,
            jitter_ms: None,
        });
        assert_eq!(
            tone_of(&network_tile(Some(Ok(&lossy)), EN)),
            Some(Tone::Warn)
        );
        let dead = network(Probe {
            avg_ms: None,
            loss_pct: 100.0,
            jitter_ms: None,
        });
        assert_eq!(
            tone_of(&network_tile(Some(Ok(&dead)), EN)),
            Some(Tone::Danger)
        );
        let mut none = clean;
        none.samples.clear();
        assert_eq!(network_tile(Some(Ok(&none)), EN), TileView::Empty);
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

    fn optimize(rows: Vec<TweakRow>) -> OptimizeOverview {
        OptimizeOverview {
            facts: HardwareFacts {
                cpu_vendor: CpuVendor::Amd,
                is_laptop: false,
                met: Vec::new(),
                edition: "Professional".to_owned(),
                build: 26_100,
            },
            rows,
        }
    }

    #[test]
    fn the_optimize_tile_counts_the_base_settings_still_to_apply() {
        let overview = optimize(vec![
            row(TweakId::FileExtensions, Focus::Base, TweakState::Done),
            row(TweakId::ClassicContextMenu, Focus::Base, TweakState::Todo),
            row(TweakId::EndTask, Focus::Base, TweakState::Todo),
            row(TweakId::GameMode, Focus::Games, TweakState::Todo),
        ]);
        let view = optimize_tile(Some(Ok(&overview)), EN);
        assert_eq!(tile(&view).reading, "2");
        assert_eq!(tile(&view).hint, "1 of 3 base settings hold");
        assert_eq!(tone_of(&view), Some(Tone::Accent));
        let held = optimize(vec![row(
            TweakId::FileExtensions,
            Focus::Base,
            TweakState::Done,
        )]);
        let view = optimize_tile(Some(Ok(&held)), EN);
        assert_eq!(tile(&view).reading, "0");
        assert_eq!(tone_of(&view), Some(Tone::Ok));
    }

    #[test]
    fn a_tile_without_an_answer_loads_and_a_failure_keeps_its_message() {
        assert_eq!(errors_tile(None, EN), TileView::Loading);
        assert_eq!(disks_tile(None, "C", EN), TileView::Loading);
        assert_eq!(runners_tile(None, EN), TileView::Loading);
        assert_eq!(sensors_tile(None, EN), TileView::Loading);
        assert_eq!(startup_tile(None, EN), TileView::Loading);
        assert_eq!(updates_tile(None, EN), TileView::Loading);
        assert_eq!(network_tile(None, EN), TileView::Loading);
        assert_eq!(optimize_tile(None, EN), TileView::Loading);
        assert_eq!(startup_tile(Some(Err("no")), EN), TileView::Error("no"));
    }

    fn ok_tile() -> TileView {
        ready("1".to_owned(), "hint".to_owned(), None, EN)
    }

    fn all_with(view: &TileView) -> Vec<(Module, TileView)> {
        Module::ALL
            .into_iter()
            .map(|module| (module, view.clone()))
            .collect()
    }

    #[test]
    fn the_overview_loads_while_every_tile_loads() {
        assert_eq!(
            overview_view(all_with(&TileView::Loading), None, EN),
            OverviewView::Loading
        );
        let mut tiles = all_with(&TileView::Loading);
        tiles[3].1 = ok_tile();
        assert!(matches!(
            overview_view(tiles, None, EN),
            OverviewView::Ready(_)
        ));
    }

    #[test]
    fn the_overview_fails_when_every_tile_failed() {
        assert_eq!(
            overview_view(all_with(&TileView::Error("down")), None, EN),
            OverviewView::Error("down")
        );
    }

    #[test]
    fn the_overview_is_partial_with_the_count_of_the_failed() {
        let mut tiles = all_with(&ok_tile());
        tiles[1].1 = TileView::Error("down");
        tiles[4].1 = TileView::Error("down");
        let OverviewView::Partial {
            tiles,
            failed,
            message,
        } = overview_view(tiles, None, EN)
        else {
            panic!("not partial");
        };
        assert_eq!(failed, 2);
        assert_eq!(message, "2 sections did not answer");
        assert_eq!(tiles.len(), 8);
    }

    #[test]
    fn the_overview_keeps_the_order_and_empty_tiles_are_not_failures() {
        let mut tiles = all_with(&TileView::Empty);
        tiles[0].1 = ok_tile();
        let OverviewView::Ready(cards) = overview_view(tiles, None, EN) else {
            panic!("not ready");
        };
        let modules: Vec<Module> = cards.iter().map(|card| card.module).collect();
        assert_eq!(modules, Module::ALL);
    }

    #[test]
    fn the_runners_tile_is_dropped_only_when_the_pc_has_no_runners() {
        let modules = |present| {
            let OverviewView::Ready(cards) = overview_view(all_with(&ok_tile()), present, EN)
            else {
                panic!("not ready");
            };
            cards.iter().map(|card| card.module).collect::<Vec<_>>()
        };
        assert_eq!(modules(Some(false)).len(), 7);
        assert!(!modules(Some(false)).contains(&Module::Runners));
        assert!(modules(Some(true)).contains(&Module::Runners));
        assert!(modules(None).contains(&Module::Runners));
    }

    #[test]
    fn a_failed_runners_tile_that_is_dropped_does_not_count() {
        let mut tiles = all_with(&ok_tile());
        tiles[2].1 = TileView::Error("down");
        assert!(matches!(
            overview_view(tiles, Some(false), EN),
            OverviewView::Ready(_)
        ));
    }

    #[test]
    fn the_tone_words_come_in_both_languages() {
        assert_eq!(tone_word(Tone::Ok, Locale::Ru), "В норме");
        assert_eq!(tone_word(Tone::Warn, Locale::Ru), "Внимание");
        assert_eq!(tone_word(Tone::Danger, Locale::Ru), "Проблема");
        assert_eq!(tone_word(Tone::Danger, EN), "Problem");
    }
}
