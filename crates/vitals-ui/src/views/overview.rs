//! The overview as data: one tile per module, read from the one answer of the overview command, and the screen over
//! the tiles. No markup here; `ui::overview` draws these.
//!
//! The core judges every part, so the tone of a tile is the one it sent; the window only finds the words and the
//! format of the readings, with the helpers of the section a tile opens.

use vitals_ipc::{CommandErrorBody, DisksPart, Overview, Part, PartId, RunnersPart, SensorsPart};

use crate::format;
use crate::i18n::Locale;
use crate::ipc::IpcError;
use crate::modules::Module;
use crate::views::disks::Tone;
use crate::views::network::{probe_hint, probe_value};
use crate::views::sensors::{celsius, percent};

/// What a tile shows once its part answered
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileReady {
    pub reading: String,
    pub hint: String,
    /// The tone and the word of its pill: a tone is never colour alone
    pub tone: Option<(Tone, &'static str)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TileView {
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
    /// The call failed as a whole, or every part of its answer did
    Error(&'static str),
    Ready(Board),
}

/// The word of the pill of a tone; a thing to do reads "To do", not "Attention".
pub const fn tone_word(tone: Tone, locale: Locale) -> &'static str {
    let texts = &locale.texts().overview;
    match tone {
        Tone::Ok => texts.tone_ok,
        Tone::Accent => texts.tone_todo,
        Tone::Warn => texts.tone_warn,
        Tone::Danger => texts.tone_danger,
    }
}

/// The tone of the window for the tone the core sent.
const fn ui_tone(tone: vitals_ipc::Tone) -> Tone {
    match tone {
        vitals_ipc::Tone::Ok => Tone::Ok,
        vitals_ipc::Tone::Todo => Tone::Accent,
        vitals_ipc::Tone::Warn => Tone::Warn,
        vitals_ipc::Tone::Danger => Tone::Danger,
    }
}

fn ready(
    reading: String,
    hint: String,
    tone: Option<vitals_ipc::Tone>,
    locale: Locale,
) -> TileView {
    TileView::Ready(TileReady {
        reading,
        hint,
        tone: tone
            .map(ui_tone)
            .map(|tone| (tone, tone_word(tone, locale))),
    })
}

/// A count of the contract as the count the texts take.
fn count(value: u32) -> usize {
    usize::try_from(value).unwrap_or(usize::MAX)
}

/// The tile of a part: what its reader makes of it, or the words of its failure.
fn tile_of<T>(part: &Part<T>, locale: Locale, read: impl FnOnce(&T) -> TileView) -> TileView {
    match part {
        Ok(value) => read(value),
        Err(body) => TileView::Error(part_text(body, locale)),
    }
}

/// The tile of the runners: the count online, and why there may be none.
fn runners_tile(part: &RunnersPart, locale: Locale) -> TileView {
    let texts = &locale.texts().overview;
    let missing = locale.texts().common.missing;
    let hint = match (part.counted, part.is_docker_running) {
        (_, false) => texts.runners_docker_off,
        (Some(_), true) => texts.runners_docker_on,
        (None, true) => texts.runners_not_checked,
    };
    ready(
        part.counted.map_or_else(
            || missing.to_owned(),
            |counted| format!("{}/{}", counted.online, counted.total),
        ),
        hint.to_owned(),
        part.tone,
        locale,
    )
}

/// The tile of the sensors: the CPU temperature (or load) and the GPU temperature (or memory).
fn sensors_tile(part: &SensorsPart, locale: Locale) -> TileView {
    let texts = &locale.texts().overview;
    let missing = locale.texts().common.missing;
    let Some(latest) = &part.sample else {
        return TileView::Empty;
    };
    let reading = match (latest.cpu_temp_c, latest.cpu_load_pct) {
        (Some(temp), _) => celsius(temp),
        (None, Some(load)) => percent(load),
        (None, None) => missing.to_owned(),
    };
    let hint = latest
        .gpu_temp_c
        .map(|temp| (texts.sensors_gpu_hint)(&celsius(temp)))
        .or_else(|| {
            latest
                .ram_used_pct
                .map(|used| (texts.sensors_ram_hint)(&percent(used)))
        })
        .unwrap_or_else(|| missing.to_owned());
    ready(reading, hint, part.tone, locale)
}

/// The tile of a module, or `None` when the PC has no such module to show (no runners).
fn tile_for(overview: &Overview, module: Module, locale: Locale) -> Option<TileView> {
    let texts = &locale.texts().overview;
    let missing = locale.texts().common.missing;
    Some(match module {
        Module::Errors => tile_of(&overview.errors, locale, |part| {
            if !part.has_history {
                return TileView::Empty;
            }
            ready(
                part.days_without_crash
                    .map_or_else(|| missing.to_owned(), |days| days.to_string()),
                (texts.errors_hint)(part.crash_like),
                part.tone,
                locale,
            )
        }),
        Module::Disks => tile_of(&overview.disks, locale, |part| {
            part.volume.as_ref().map_or(TileView::Empty, |volume| {
                let used = (texts.disks_hint)(volume.used_pct);
                let hint = if is_drive_health_unknown(part) {
                    format!("{used} · {}", texts.disks_health_unknown)
                } else {
                    used
                };
                ready(
                    format::bytes(volume.free_bytes, locale),
                    hint,
                    part.tone,
                    locale,
                )
            })
        }),
        Module::Runners => tile_of(overview.runners.as_ref()?, locale, |part| {
            runners_tile(part, locale)
        }),
        Module::Sensors => tile_of(&overview.sensors, locale, |part| sensors_tile(part, locale)),
        Module::Startup => tile_of(&overview.startup, locale, |part| {
            if part.listed == 0 {
                return TileView::Empty;
            }
            ready(
                part.starting.to_string(),
                (texts.startup_hint)(count(part.heavy)),
                part.tone,
                locale,
            )
        }),
        Module::Updates => tile_of(&overview.updates, locale, |part| {
            if part.no_winget {
                return TileView::Empty;
            }
            let updates = &locale.texts().updates;
            let hint = if part.is_busy {
                texts.updates_busy.to_owned()
            } else {
                part.checked_at.and_then(format::local_time).map_or_else(
                    || updates.never_checked.to_owned(),
                    |time| (updates.checked)(&format::date_time(time, locale)),
                )
            };
            ready(part.pending.to_string(), hint, part.tone, locale)
        }),
        Module::Network => tile_of(&overview.network, locale, |part| {
            part.internet.as_ref().map_or(TileView::Empty, |probe| {
                ready(
                    probe_value(Some(probe), locale),
                    probe_hint(probe, locale),
                    part.tone,
                    locale,
                )
            })
        }),
        Module::Optimize => tile_of(&overview.optimize, locale, |part| {
            ready(
                part.todo.to_string(),
                (texts.optimize_hint)(count(part.held), count(part.offered)),
                part.tone,
                locale,
            )
        }),
    })
}

/// The one line over the tiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    AllOk,
    /// How many sections the core put on its attention list
    Attention(usize),
    /// Nothing asks for attention, but not every section answered
    Partial,
}

/// The answered overview: the verdict, the banner of the failed parts and the two grids of tiles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    pub verdict: Verdict,
    pub banner: Option<String>,
    /// The sections of the core's attention list, in its order
    pub attention: Vec<TileCard>,
    /// Every other section, in the order of `Module::ALL`
    pub calm: Vec<TileCard>,
}

/// The module that shows a part.
const fn module_of(part: PartId) -> Module {
    match part {
        PartId::Errors => Module::Errors,
        PartId::Disks => Module::Disks,
        PartId::Runners => Module::Runners,
        PartId::Sensors => Module::Sensors,
        PartId::Startup => Module::Startup,
        PartId::Updates => Module::Updates,
        PartId::Network => Module::Network,
        PartId::Optimize => Module::Optimize,
    }
}

/// The drives answered and nothing says how they are: WMI failed, or Windows does not know. The other parts without a
/// tone name their reason on their tile; this one holds back the verdict that all is well.
const fn is_drive_health_unknown(part: &DisksPart) -> bool {
    part.tone.is_none()
}

/// The board over an answered overview: the sections the core lists for attention, then every other section in the
/// order of `Module::ALL`. A failed part is a calm tile that says so, counted by the banner.
pub fn board_of(overview: &Overview, locale: Locale) -> Board {
    let card = |module| tile_for(overview, module, locale).map(|view| TileCard { module, view });
    let attention: Vec<TileCard> = overview
        .attention
        .iter()
        .filter_map(|part| card(module_of(*part)))
        .collect();
    let calm: Vec<TileCard> = Module::ALL
        .into_iter()
        .filter(|module| attention.iter().all(|listed| listed.module != *module))
        .filter_map(card)
        .collect();
    let failed = calm
        .iter()
        .filter(|tile| matches!(tile.view, TileView::Error(_)))
        .count();
    let verdict = if !attention.is_empty() {
        Verdict::Attention(attention.len())
    } else if failed > 0 || overview.disks.as_ref().is_ok_and(is_drive_health_unknown) {
        Verdict::Partial
    } else {
        Verdict::AllOk
    };
    Board {
        verdict,
        banner: (failed > 0).then(|| (locale.texts().overview.partial)(failed)),
        attention,
        calm,
    }
}

/// The words of a verdict.
pub fn verdict_text(verdict: Verdict, locale: Locale) -> String {
    let texts = &locale.texts().overview;
    match verdict {
        Verdict::AllOk => texts.verdict_ok.to_owned(),
        Verdict::Attention(count) => (texts.verdict_attention)(count),
        Verdict::Partial => texts.verdict_partial.to_owned(),
    }
}

/// The tone of the verdict: the worst of its sections, which the core lists first; none when not all is known.
pub fn verdict_tone(board: &Board) -> Option<Tone> {
    match board.verdict {
        Verdict::AllOk => Some(Tone::Ok),
        Verdict::Partial => None,
        Verdict::Attention(_) => board.attention.first().and_then(|card| match &card.view {
            TileView::Ready(ready) => ready.tone.map(|(tone, _)| tone),
            TileView::Error(_) | TileView::Empty => None,
        }),
    }
}

/// The screen over the one answer of the overview command. `None` is the answer not yet here; the call that failed as
/// a whole, or in every part, is an error of the screen.
pub fn screen_of(answer: Option<Result<&Overview, &'static str>>, locale: Locale) -> OverviewView {
    let overview = match answer {
        None => return OverviewView::Loading,
        Some(Err(message)) => return OverviewView::Error(message),
        Some(Ok(overview)) => overview,
    };
    let board = board_of(overview, locale);
    let first_failure = board.calm.first().and_then(|card| match card.view {
        TileView::Error(message) => Some(message),
        _ => None,
    });
    match first_failure {
        Some(message)
            if board.attention.is_empty()
                && board
                    .calm
                    .iter()
                    .all(|card| matches!(card.view, TileView::Error(_))) =>
        {
            OverviewView::Error(message)
        }
        _ => OverviewView::Ready(board),
    }
}

/// What a failed part says, by the kind of its failure.
pub fn part_text(body: &CommandErrorBody, locale: Locale) -> &'static str {
    IpcError::from_body(body).text(locale)
}

#[cfg(test)]
mod tests {
    use vitals_ipc::{
        CommandErrorKind, DisksPart, ErrorsPart, NetworkPart, OptimizePart, PartId, Probe,
        RunnerCount, RunnersPart, SensorPoint, SensorsPart, StartupPart, SystemVolume,
        Tone as Wire, UpdatesPart,
    };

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

    const GIB: u64 = 1024 * 1024 * 1024;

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
    fn the_tone_words_come_in_both_languages() {
        assert_eq!(tone_word(Tone::Ok, Locale::Ru), "В норме");
        assert_eq!(tone_word(Tone::Warn, Locale::Ru), "Внимание");
        assert_eq!(tone_word(Tone::Danger, Locale::Ru), "Проблема");
        assert_eq!(tone_word(Tone::Danger, EN), "Problem");
    }

    fn failed(kind: CommandErrorKind) -> CommandErrorBody {
        CommandErrorBody {
            kind,
            message: "raw".to_owned(),
        }
    }

    /// An answer in which every part reads well, with the readings of the tests above.
    fn quiet() -> Overview {
        Overview {
            errors: Ok(ErrorsPart {
                days_without_crash: Some(12),
                has_history: true,
                crash_like: 0,
                tone: Some(Wire::Ok),
            }),
            disks: Ok(DisksPart {
                volume: Some(SystemVolume {
                    letter: "C".to_owned(),
                    free_bytes: 50 * GIB,
                    used_pct: 75,
                }),
                tone: Some(Wire::Ok),
            }),
            runners: Some(Ok(RunnersPart {
                counted: Some(RunnerCount {
                    online: 2,
                    total: 2,
                }),
                is_docker_running: true,
                tone: Some(Wire::Ok),
            })),
            sensors: Ok(SensorsPart {
                sample: Some(SensorPoint {
                    gpu_temp_c: Some(55.0),
                    ram_used_pct: Some(41.0),
                    ..point(400, Some(71.4), Some(30.0))
                }),
                tone: Some(Wire::Ok),
            }),
            startup: Ok(StartupPart {
                listed: 3,
                starting: 2,
                heavy: 1,
                tone: Some(Wire::Warn),
            }),
            updates: Ok(UpdatesPart {
                pending: 0,
                is_busy: false,
                checked_at: None,
                no_winget: false,
                tone: None,
            }),
            network: Ok(NetworkPart {
                internet: Some(Probe {
                    avg_ms: Some(12.0),
                    loss_pct: 0.0,
                    jitter_ms: Some(1.5),
                }),
                tone: Some(Wire::Ok),
            }),
            optimize: Ok(OptimizePart {
                todo: 2,
                held: 1,
                offered: 3,
                tone: Some(Wire::Todo),
            }),
            attention: Vec::new(),
        }
    }

    /// The tiles of both grids: the attention first, then the calm ones.
    fn cards(view: &OverviewView) -> Vec<TileCard> {
        match view {
            OverviewView::Ready(board) => [board.attention.clone(), board.calm.clone()].concat(),
            other => panic!("no tiles: {other:?}"),
        }
    }

    /// The tile of a module in the screen of an answer.
    fn read(overview: &Overview, module: Module, locale: Locale) -> TileView {
        let view = screen_of(Some(Ok(overview)), locale);
        cards(&view)
            .iter()
            .find(|card| card.module == module)
            .map_or_else(
                || panic!("no tile for {module:?}"),
                |card| card.view.clone(),
            )
    }

    #[test]
    fn the_errors_part_reads_the_days_and_the_events() {
        let view = read(&quiet(), Module::Errors, EN);
        assert_eq!(tile(&view).reading, "12");
        assert_eq!(tile(&view).hint, "Crash-like events in 30 days: 0");
        assert_eq!(tone_of(&view), Some(Tone::Ok));
        assert_eq!(tile(&view).tone.map(|tone| tone.1), Some("OK"));

        let mut noisy = quiet();
        noisy.errors = Ok(ErrorsPart {
            days_without_crash: Some(3),
            has_history: true,
            crash_like: 7,
            tone: Some(Wire::Warn),
        });
        let view = read(&noisy, Module::Errors, EN);
        assert_eq!(tile(&view).hint, "Crash-like events in 30 days: 7");
        assert_eq!(tone_of(&view), Some(Tone::Warn));
        assert_eq!(tile(&view).tone.map(|tone| tone.1), Some("Attention"));
    }

    #[test]
    fn the_errors_part_without_a_count_reads_a_dash_and_without_history_is_empty() {
        let mut none = quiet();
        none.errors = Ok(ErrorsPart {
            days_without_crash: None,
            has_history: true,
            crash_like: 0,
            tone: None,
        });
        let view = read(&none, Module::Errors, EN);
        assert_eq!(tile(&view).reading, "—");
        assert_eq!(tone_of(&view), None);
        let mut fresh = quiet();
        fresh.errors = Ok(ErrorsPart {
            days_without_crash: None,
            has_history: false,
            crash_like: 0,
            tone: None,
        });
        assert_eq!(read(&fresh, Module::Errors, EN), TileView::Empty);
    }

    #[test]
    fn the_disks_part_reads_the_system_volume() {
        let view = read(&quiet(), Module::Disks, EN);
        assert_eq!(tile(&view).reading, "50.0 GB");
        assert_eq!(tile(&view).hint, "Used 75 %");
        assert_eq!(tone_of(&view), Some(Tone::Ok));
        let mut none = quiet();
        none.disks = Ok(DisksPart {
            volume: None,
            tone: None,
        });
        assert_eq!(read(&none, Module::Disks, EN), TileView::Empty);
    }

    #[test]
    fn the_runners_part_counts_the_online_and_says_what_docker_does() {
        let view = read(&quiet(), Module::Runners, EN);
        assert_eq!(tile(&view).reading, "2/2");
        assert_eq!(tile(&view).hint, "Docker is running");
        assert_eq!(tone_of(&view), Some(Tone::Ok));

        let not_counted = |is_docker_running| {
            let mut overview = quiet();
            overview.runners = Some(Ok(RunnersPart {
                counted: None,
                is_docker_running,
                tone: None,
            }));
            read(&overview, Module::Runners, EN)
        };
        let off = not_counted(false);
        assert_eq!(tile(&off).reading, "—");
        assert_eq!(tile(&off).hint, "Not checked: Docker is off");
        assert_eq!(tone_of(&off), None);
        let on = not_counted(true);
        assert_eq!(tile(&on).reading, "—");
        assert_eq!(tile(&on).hint, "Not checked yet");
    }

    #[test]
    fn the_sensors_part_reads_the_temperature_with_the_card() {
        let view = read(&quiet(), Module::Sensors, EN);
        assert_eq!(tile(&view).reading, "71 °C");
        assert_eq!(tile(&view).hint, "GPU 55 °C");
        assert_eq!(tone_of(&view), Some(Tone::Ok));
    }

    #[test]
    fn the_sensors_part_reads_the_load_and_the_memory_without_a_temperature() {
        let mut overview = quiet();
        overview.sensors = Ok(SensorsPart {
            sample: Some(SensorPoint {
                ram_used_pct: Some(41.0),
                ..point(0, None, Some(30.0))
            }),
            tone: None,
        });
        let view = read(&overview, Module::Sensors, EN);
        assert_eq!(tile(&view).reading, "30 %");
        assert_eq!(tile(&view).hint, "RAM used 41 %");
        assert_eq!(tone_of(&view), None);
        overview.sensors = Ok(SensorsPart {
            sample: None,
            tone: None,
        });
        assert_eq!(read(&overview, Module::Sensors, EN), TileView::Empty);
    }

    #[test]
    fn the_startup_part_counts_what_starts_and_what_weighs_much() {
        let view = read(&quiet(), Module::Startup, EN);
        assert_eq!(tile(&view).reading, "2");
        assert_eq!(tile(&view).hint, "1 with high impact");
        assert_eq!(tone_of(&view), Some(Tone::Warn));
        let mut none = quiet();
        none.startup = Ok(StartupPart {
            listed: 0,
            starting: 0,
            heavy: 0,
            tone: None,
        });
        assert_eq!(read(&none, Module::Startup, EN), TileView::Empty);
    }

    #[test]
    fn the_updates_part_counts_the_packages_and_is_empty_without_winget() {
        let mut overview = quiet();
        overview.updates = Ok(UpdatesPart {
            pending: 3,
            is_busy: false,
            checked_at: Some(1_765_000_000),
            no_winget: false,
            tone: Some(Wire::Todo),
        });
        let view = read(&overview, Module::Updates, EN);
        assert_eq!(tile(&view).reading, "3");
        assert_eq!(tone_of(&view), Some(Tone::Accent));
        let never = read(&quiet(), Module::Updates, EN);
        assert_eq!(tile(&never).reading, "0");
        assert_eq!(tile(&never).hint, EN.texts().updates.never_checked);
        assert_eq!(tone_of(&never), None);
        overview.updates = Ok(UpdatesPart {
            pending: 0,
            is_busy: false,
            checked_at: None,
            no_winget: true,
            tone: None,
        });
        assert_eq!(read(&overview, Module::Updates, EN), TileView::Empty);
    }

    #[test]
    fn the_network_part_reads_the_probe() {
        let view = read(&quiet(), Module::Network, EN);
        assert_eq!(tile(&view).reading, "12.0 ms");
        assert_eq!(tile(&view).hint, "loss 0 % · jitter 1.5 ms");
        assert_eq!(tone_of(&view), Some(Tone::Ok));
        let mut none = quiet();
        none.network = Ok(NetworkPart {
            internet: None,
            tone: None,
        });
        assert_eq!(read(&none, Module::Network, EN), TileView::Empty);
    }

    #[test]
    fn the_optimize_part_counts_the_settings_still_to_apply() {
        let view = read(&quiet(), Module::Optimize, EN);
        assert_eq!(tile(&view).reading, "2");
        assert_eq!(tile(&view).hint, "1 of 3 base settings hold");
        assert_eq!(tone_of(&view), Some(Tone::Accent));
        let mut held = quiet();
        held.optimize = Ok(OptimizePart {
            todo: 0,
            held: 1,
            offered: 1,
            tone: Some(Wire::Ok),
        });
        let view = read(&held, Module::Optimize, EN);
        assert_eq!(tile(&view).reading, "0");
        assert_eq!(tone_of(&view), Some(Tone::Ok));
    }

    #[test]
    fn the_tones_map_to_the_ui_tones_and_their_words() {
        let words = |locale: Locale| {
            [Wire::Ok, Wire::Todo, Wire::Warn, Wire::Danger].map(|wire| {
                let mut overview = quiet();
                overview.optimize = Ok(OptimizePart {
                    todo: 1,
                    held: 0,
                    offered: 1,
                    tone: Some(wire),
                });
                let view = read(&overview, Module::Optimize, locale);
                tile(&view).tone.expect("a tone")
            })
        };
        assert_eq!(
            words(EN),
            [
                (Tone::Ok, "OK"),
                (Tone::Accent, "To do"),
                (Tone::Warn, "Attention"),
                (Tone::Danger, "Problem"),
            ]
        );
        assert_eq!(
            words(Locale::Ru),
            [
                (Tone::Ok, "В норме"),
                (Tone::Accent, "К применению"),
                (Tone::Warn, "Внимание"),
                (Tone::Danger, "Проблема"),
            ]
        );
    }

    #[test]
    fn the_screen_loads_without_an_answer_and_fails_with_the_message_of_the_call() {
        assert_eq!(screen_of(None, EN), OverviewView::Loading);
        assert_eq!(
            screen_of(Some(Err("down")), EN),
            OverviewView::Error("down")
        );
    }

    #[test]
    fn the_screen_keeps_the_tiles_in_the_order_of_the_modules() {
        let view = screen_of(Some(Ok(&quiet())), EN);
        assert!(matches!(view, OverviewView::Ready(_)));
        let modules: Vec<Module> = cards(&view).iter().map(|card| card.module).collect();
        assert_eq!(modules, Module::ALL);
    }

    #[test]
    fn the_screen_without_runners_has_seven_tiles() {
        let mut overview = quiet();
        overview.runners = None;
        let view = screen_of(Some(Ok(&overview)), EN);
        assert!(matches!(view, OverviewView::Ready(_)));
        let modules: Vec<Module> = cards(&view).iter().map(|card| card.module).collect();
        assert_eq!(modules.len(), 7);
        assert!(!modules.contains(&Module::Runners));
    }

    #[test]
    fn empty_parts_are_tiles_and_not_failures() {
        let mut overview = quiet();
        overview.errors = Ok(ErrorsPart {
            days_without_crash: None,
            has_history: false,
            crash_like: 0,
            tone: None,
        });
        overview.disks = Ok(DisksPart {
            volume: None,
            tone: None,
        });
        overview.sensors = Ok(SensorsPart {
            sample: None,
            tone: None,
        });
        let view = screen_of(Some(Ok(&overview)), EN);
        assert!(matches!(view, OverviewView::Ready(_)));
        let empty = cards(&view)
            .iter()
            .filter(|card| card.view == TileView::Empty)
            .count();
        assert_eq!(empty, 3);
    }

    #[test]
    fn the_screen_fails_with_the_first_text_when_every_part_failed() {
        let mut overview = quiet();
        overview.errors = Err(failed(CommandErrorKind::Storage));
        overview.disks = Err(failed(CommandErrorKind::Io));
        overview.runners = Some(Err(failed(CommandErrorKind::Io)));
        overview.sensors = Err(failed(CommandErrorKind::Io));
        overview.startup = Err(failed(CommandErrorKind::Io));
        overview.updates = Err(failed(CommandErrorKind::Io));
        overview.network = Err(failed(CommandErrorKind::Io));
        overview.optimize = Err(failed(CommandErrorKind::Io));
        assert_eq!(
            screen_of(Some(Ok(&overview)), EN),
            OverviewView::Error(EN.texts().common.storage)
        );
        overview.runners = None;
        assert_eq!(
            screen_of(Some(Ok(&overview)), EN),
            OverviewView::Error(EN.texts().common.storage)
        );
    }

    #[test]
    fn the_screen_keeps_the_one_attention_tile_when_every_other_part_failed() {
        let mut overview = troubled();
        overview.attention = vec![PartId::Disks];
        overview.errors = Err(failed(CommandErrorKind::Storage));
        overview.runners = Some(Err(failed(CommandErrorKind::Io)));
        overview.sensors = Err(failed(CommandErrorKind::Io));
        overview.startup = Err(failed(CommandErrorKind::Io));
        overview.updates = Err(failed(CommandErrorKind::Io));
        overview.network = Err(failed(CommandErrorKind::Io));
        overview.optimize = Err(failed(CommandErrorKind::Io));
        let view = screen_of(Some(Ok(&overview)), EN);
        let OverviewView::Ready(board) = view else {
            panic!("not ready: {view:?}");
        };
        assert_eq!(board.verdict, Verdict::Attention(1));
        assert_eq!(modules(&board.attention), [Module::Disks]);
        assert_eq!(board.banner.as_deref(), Some("7 sections did not answer"));
    }

    #[test]
    fn the_screen_is_partial_with_the_count_of_the_failed_parts() {
        let mut overview = quiet();
        overview.disks = Err(failed(CommandErrorKind::Io));
        overview.network = Err(failed(CommandErrorKind::Storage));
        let view = screen_of(Some(Ok(&overview)), EN);
        let OverviewView::Ready(board) = &view else {
            panic!("not ready: {view:?}");
        };
        assert_eq!(board.banner.as_deref(), Some("2 sections did not answer"));
        let tiles = cards(&view);
        assert_eq!(tiles.len(), 8);
        assert_eq!(
            read(&overview, Module::Disks, EN),
            TileView::Error(EN.texts().common.unexpected)
        );
        assert_eq!(
            read(&overview, Module::Network, EN),
            TileView::Error(EN.texts().common.storage)
        );
        assert_eq!(tile(&read(&overview, Module::Errors, EN)).reading, "12");
    }

    #[test]
    fn a_failed_part_says_what_its_kind_means() {
        let texts = &EN.texts().common;
        assert_eq!(
            part_text(&failed(CommandErrorKind::Storage), EN),
            texts.storage
        );
        assert_eq!(
            part_text(&failed(CommandErrorKind::Io), EN),
            texts.unexpected
        );
        assert_eq!(
            part_text(&failed(CommandErrorKind::Invalid), EN),
            texts.unexpected
        );
        assert_eq!(
            part_text(&failed(CommandErrorKind::Storage), Locale::Ru),
            Locale::Ru.texts().common.storage
        );
    }

    /// The quiet answer with its one warning settled: no part asks for attention.
    fn all_ok() -> Overview {
        let mut overview = quiet();
        overview.startup = Ok(StartupPart {
            listed: 3,
            starting: 2,
            heavy: 0,
            tone: Some(Wire::Ok),
        });
        overview
    }

    /// Disks in danger, errors and startup with a warning, listed as the core lists them.
    fn troubled() -> Overview {
        let mut overview = quiet();
        overview.errors = Ok(ErrorsPart {
            days_without_crash: Some(3),
            has_history: true,
            crash_like: 7,
            tone: Some(Wire::Warn),
        });
        overview.disks = Ok(DisksPart {
            volume: Some(SystemVolume {
                letter: "C".to_owned(),
                free_bytes: 50 * GIB,
                used_pct: 75,
            }),
            tone: Some(Wire::Danger),
        });
        overview.attention = vec![PartId::Disks, PartId::Errors, PartId::Startup];
        overview
    }

    fn modules(cards: &[TileCard]) -> Vec<Module> {
        cards.iter().map(|card| card.module).collect()
    }

    fn view_in(cards: &[TileCard], module: Module) -> &TileView {
        cards
            .iter()
            .find(|card| card.module == module)
            .map_or_else(|| panic!("no tile for {module:?}"), |card| &card.view)
    }

    #[test]
    fn the_board_is_all_ok_when_every_part_answered_and_none_asks_for_attention() {
        let board = board_of(&all_ok(), EN);
        assert_eq!(board.verdict, Verdict::AllOk);
        assert_eq!(board.banner, None);
        assert_eq!(board.attention, Vec::new());
        assert_eq!(modules(&board.calm), Module::ALL);
        assert_eq!(tile(view_in(&board.calm, Module::Disks)).hint, "Used 75 %");
    }

    #[test]
    fn the_board_puts_the_attention_tiles_first_in_the_order_of_the_core() {
        let board = board_of(&troubled(), EN);
        assert_eq!(board.verdict, Verdict::Attention(3));
        assert_eq!(board.banner, None);
        assert_eq!(
            modules(&board.attention),
            [Module::Disks, Module::Errors, Module::Startup]
        );
        assert_eq!(
            modules(&board.calm),
            [
                Module::Runners,
                Module::Sensors,
                Module::Updates,
                Module::Network,
                Module::Optimize,
            ]
        );
        let disks = view_in(&board.attention, Module::Disks);
        assert_eq!(tile(disks).reading, "50.0 GB");
        assert_eq!(tile(disks).hint, "Used 75 %");
        assert_eq!(tone_of(disks), Some(Tone::Danger));
    }

    #[test]
    fn the_board_is_partial_when_a_part_failed_and_none_asks_for_attention() {
        let mut overview = all_ok();
        overview.network = Err(failed(CommandErrorKind::Storage));
        let board = board_of(&overview, EN);
        assert_eq!(board.verdict, Verdict::Partial);
        assert_eq!(board.banner.as_deref(), Some("1 section did not answer"));
        assert_eq!(board.attention, Vec::new());
        assert_eq!(modules(&board.calm), Module::ALL);
        assert_eq!(
            view_in(&board.calm, Module::Network),
            &TileView::Error(EN.texts().common.storage)
        );
    }

    #[test]
    fn the_board_counts_the_attention_and_keeps_the_banner_of_a_failed_part() {
        let mut overview = troubled();
        overview.network = Err(failed(CommandErrorKind::Io));
        let board = board_of(&overview, EN);
        assert_eq!(board.verdict, Verdict::Attention(3));
        assert_eq!(board.banner.as_deref(), Some("1 section did not answer"));
        assert_eq!(
            view_in(&board.calm, Module::Network),
            &TileView::Error(EN.texts().common.unexpected)
        );
    }

    #[test]
    fn drives_without_a_tone_hold_back_all_ok_and_the_tile_says_why() {
        let mut overview = all_ok();
        overview.disks = Ok(DisksPart {
            volume: Some(SystemVolume {
                letter: "C".to_owned(),
                free_bytes: 50 * GIB,
                used_pct: 75,
            }),
            tone: None,
        });
        let board = board_of(&overview, EN);
        assert_eq!(board.verdict, Verdict::Partial);
        assert_eq!(board.banner, None);
        let disks = view_in(&board.calm, Module::Disks);
        assert_eq!(tile(disks).reading, "50.0 GB");
        assert_eq!(tile(disks).hint, "Used 75 % · drive health unknown");
        assert_eq!(tone_of(disks), None);
    }

    #[test]
    fn drives_without_a_volume_and_without_a_tone_hold_back_all_ok() {
        let mut overview = all_ok();
        overview.disks = Ok(DisksPart {
            volume: None,
            tone: None,
        });
        let board = board_of(&overview, EN);
        assert_eq!(board.verdict, Verdict::Partial);
        assert_eq!(board.banner, None);
        assert_eq!(view_in(&board.calm, Module::Disks), &TileView::Empty);
    }

    #[test]
    fn the_other_parts_without_a_tone_name_their_reason_and_stay_all_ok() {
        // quiet() already holds updates that were never checked, with no tone
        assert!(
            matches!(&all_ok().updates, Ok(part) if part.checked_at.is_none() && part.tone.is_none())
        );
        let mut docker_off = all_ok();
        docker_off.runners = Some(Ok(RunnersPart {
            counted: None,
            is_docker_running: false,
            tone: None,
        }));
        assert_eq!(board_of(&docker_off, EN).verdict, Verdict::AllOk);
        let mut no_sample = all_ok();
        no_sample.sensors = Ok(SensorsPart {
            sample: None,
            tone: None,
        });
        assert_eq!(board_of(&no_sample, EN).verdict, Verdict::AllOk);
    }

    #[test]
    fn a_thing_to_do_is_not_attention() {
        let mut overview = all_ok();
        overview.updates = Ok(UpdatesPart {
            pending: 3,
            is_busy: false,
            checked_at: Some(1_765_000_000),
            no_winget: false,
            tone: Some(Wire::Todo),
        });
        let board = board_of(&overview, EN);
        assert_eq!(board.verdict, Verdict::AllOk);
        assert_eq!(board.attention, Vec::new());
        assert_eq!(
            tone_of(view_in(&board.calm, Module::Updates)),
            Some(Tone::Accent)
        );
    }

    #[test]
    fn the_board_without_runners_has_seven_tiles() {
        let mut overview = all_ok();
        overview.runners = None;
        let board = board_of(&overview, EN);
        assert_eq!(board.verdict, Verdict::AllOk);
        assert_eq!(board.attention, Vec::new());
        assert_eq!(board.calm.len(), 7);
        assert!(!modules(&board.calm).contains(&Module::Runners));
    }

    #[test]
    fn the_verdict_counts_the_sections_in_the_forms_of_the_language() {
        let ru = |count| verdict_text(Verdict::Attention(count), Locale::Ru);
        assert_eq!(ru(1), "1 раздел требует внимания");
        assert_eq!(ru(2), "2 раздела требуют внимания");
        assert_eq!(ru(5), "5 разделов требуют внимания");
        assert_eq!(ru(11), "11 разделов требуют внимания");
        assert_eq!(ru(21), "21 раздел требует внимания");
        assert_eq!(ru(22), "22 раздела требуют внимания");
        assert_eq!(
            verdict_text(Verdict::Attention(1), EN),
            "1 section needs attention"
        );
        assert_eq!(
            verdict_text(Verdict::Attention(2), EN),
            "2 sections need attention"
        );
    }

    #[test]
    fn the_verdict_takes_the_tone_of_its_worst_section() {
        assert_eq!(verdict_tone(&board_of(&all_ok(), EN)), Some(Tone::Ok));
        assert_eq!(verdict_tone(&board_of(&troubled(), EN)), Some(Tone::Danger));
        let mut warned = quiet();
        warned.attention = vec![PartId::Startup];
        assert_eq!(verdict_tone(&board_of(&warned, EN)), Some(Tone::Warn));
        let mut partial = all_ok();
        partial.network = Err(failed(CommandErrorKind::Io));
        assert_eq!(verdict_tone(&board_of(&partial, EN)), None);
    }

    #[test]
    fn the_verdict_without_a_count_reads_in_both_languages() {
        assert_eq!(verdict_text(Verdict::AllOk, Locale::Ru), "Всё в порядке");
        assert_eq!(verdict_text(Verdict::AllOk, EN), "All OK");
        assert_eq!(
            verdict_text(Verdict::Partial, Locale::Ru),
            "Нет проблем в разделах, которые ответили"
        );
        assert_eq!(
            verdict_text(Verdict::Partial, EN),
            "No problems in the sections that answered"
        );
    }
}
