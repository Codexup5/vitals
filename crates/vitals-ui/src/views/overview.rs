//! The overview as data: the screen over the one answer of the overview command. The verdict and what to do come from
//! `advice`, the reading tiles from `readings`, the disk bar from `usage`; the rest of the system is laid out here. No
//! markup; `ui::overview` draws these.

use chrono::Days;
use vitals_ipc::{
    CommandErrorBody, ErrorsPart, OptimizePart, Overview, Part, RunnersPart, StartupPart,
    UpdatesPart,
};

use crate::format;
use crate::i18n::Locale;
use crate::ipc::IpcError;
use crate::modules::Module;
use crate::views::advice::{
    Mood, Todo, Verdict, VerdictView, days_since_failure, todo_of, verdict_of,
};
use crate::views::readings::{Reading, readings_of};
use crate::views::usage::{UsageView, usage_view};

/// A day of the strip of failures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Day {
    Quiet,
    Failed,
    Unrecorded,
}

impl Day {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Quiet => "quiet",
            Self::Failed => "failed",
            Self::Unrecorded => "unrecorded",
        }
    }
}

/// The failures of the days the errors screen counts
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Strip {
    pub title: String,
    /// The date of the last failure among those days; `None` where there is none
    pub last: Option<String>,
    /// The oldest first
    pub days: Vec<Day>,
}

/// A row of the rest of the system
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fact {
    pub module: Module,
    /// What the section reports, or why it could not
    pub value: Result<String, &'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rest {
    /// An error: the words that say why there is no strip
    pub strip: Result<Strip, &'static str>,
    /// No row for the runners on a PC without them
    pub facts: Vec<Fact>,
}

/// The answered overview
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub verdict: Verdict,
    /// `Ok(None)`: the system drive was not found; an error: the disks did not answer
    pub usage: Result<Option<UsageView>, &'static str>,
    pub todo_title: &'static str,
    pub todo: Vec<Todo>,
    pub rest: Rest,
    pub readings: [Reading; 4],
    /// "N sections did not answer", over the blocks that stand
    pub failed: Option<String>,
    /// The words of a refresh that failed; the page is the last answer
    pub stale: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OverviewView {
    Loading,
    /// The call failed as a whole, or every part of its answer did
    Error(&'static str),
    /// Nothing has been read yet, so there is nothing to judge
    FirstStart {
        sentence: &'static str,
        stale: Option<&'static str>,
    },
    Ready(Box<Page>),
}

/// What a failed part says, by the kind of its failure.
pub fn part_text(body: &CommandErrorBody, locale: Locale) -> &'static str {
    IpcError::from_body(body).text(locale)
}

/// The failure of each part this PC has, in the order of the modules; `None` for a part that answered.
fn failures_of(overview: &Overview) -> Vec<Option<&CommandErrorBody>> {
    [
        Some(overview.errors.as_ref().err()),
        Some(overview.disks.as_ref().err()),
        overview.runners.as_ref().map(|part| part.as_ref().err()),
        Some(overview.sensors.as_ref().err()),
        Some(overview.startup.as_ref().err()),
        Some(overview.updates.as_ref().err()),
        Some(overview.network.as_ref().err()),
        Some(overview.optimize.as_ref().err()),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// The date of the newest day of the strip with a failure, counted back from the day of the check.
fn last_failure(part: &ErrorsPart, checked_at: i64, locale: Locale) -> Option<String> {
    let back = days_since_failure(part)?;
    let today = format::local_time(checked_at)?.date();
    let day = today.checked_sub_days(Days::new(u64::from(back)))?;
    Some((locale.texts().overview.last_failure)(&format::date(
        day, locale,
    )))
}

fn strip_of(overview: &Overview, locale: Locale) -> Result<Strip, &'static str> {
    let texts = &locale.texts().overview;
    let part = overview
        .errors
        .as_ref()
        .map_err(|body| part_text(body, locale))?;
    if !part.has_history {
        return Err(texts.no_history);
    }
    Ok(Strip {
        title: (texts.failures_in)(part.crash_like),
        last: last_failure(part, overview.checked_at, locale),
        days: part
            .strip
            .iter()
            .map(|day| match day {
                None => Day::Unrecorded,
                Some(0) => Day::Quiet,
                Some(_) => Day::Failed,
            })
            .collect(),
    })
}

fn fact<T>(
    module: Module,
    part: &Part<T>,
    locale: Locale,
    read: impl FnOnce(&T) -> String,
) -> Fact {
    Fact {
        module,
        value: part
            .as_ref()
            .map(read)
            .map_err(|body| part_text(body, locale)),
    }
}

/// The runners online, or why they were not counted.
fn runners_fact(part: &RunnersPart, locale: Locale) -> String {
    let texts = &locale.texts().overview;
    match part.counted {
        Some(count) => (texts.runners_online)(count.online, count.total),
        None if part.is_docker_running => texts.runners_not_checked.to_owned(),
        None => texts.runners_docker_off.to_owned(),
    }
}

/// A count of the contract as the count the texts take.
fn count(value: u32) -> usize {
    usize::try_from(value).unwrap_or(usize::MAX)
}

fn startup_fact(part: &StartupPart, locale: Locale) -> String {
    if part.listed == 0 {
        return locale.texts().common.missing.to_owned();
    }
    (locale.texts().overview.startup_hint)(count(part.heavy))
}

/// The updates waiting; a check that never ran has counted nothing.
fn updates_fact(part: &UpdatesPart, locale: Locale) -> String {
    let texts = &locale.texts().overview;
    if part.no_winget {
        locale.texts().common.missing.to_owned()
    } else if part.is_busy {
        texts.updates_busy.to_owned()
    } else if part.checked_at.is_none() {
        locale.texts().updates.never_checked.to_owned()
    } else {
        (texts.updates_waiting)(part.pending)
    }
}

fn optimize_fact(part: &OptimizePart, locale: Locale) -> String {
    if part.offered == 0 {
        return locale.texts().common.missing.to_owned();
    }
    (locale.texts().overview.optimize_hint)(count(part.held), count(part.offered))
}

fn rest_of(overview: &Overview, locale: Locale) -> Rest {
    let runners = overview.runners.as_ref().map(|part| {
        fact(Module::Runners, part, locale, |part| {
            runners_fact(part, locale)
        })
    });
    let others = [
        fact(Module::Startup, &overview.startup, locale, |part| {
            startup_fact(part, locale)
        }),
        fact(Module::Updates, &overview.updates, locale, |part| {
            updates_fact(part, locale)
        }),
        fact(Module::Optimize, &overview.optimize, locale, |part| {
            optimize_fact(part, locale)
        }),
    ];
    Rest {
        strip: strip_of(overview, locale),
        facts: runners.into_iter().chain(others).collect(),
    }
}

fn page_of(
    overview: &Overview,
    verdict: Verdict,
    stale: Option<&'static str>,
    locale: Locale,
) -> Page {
    let texts = &locale.texts().overview;
    let failed = failures_of(overview).into_iter().flatten().count();
    let todo_title = match verdict.mood {
        Mood::Calm => texts.todo_calm_title,
        Mood::Alarm | Mood::Neutral => texts.todo_title,
    };
    Page {
        verdict,
        usage: overview
            .disks
            .as_ref()
            .map(|part| usage_view(part, locale))
            .map_err(|body| part_text(body, locale)),
        todo_title,
        todo: todo_of(overview, locale),
        rest: rest_of(overview, locale),
        readings: readings_of(overview, locale),
        failed: (failed > 0).then(|| (texts.partial)(failed)),
        stale,
    }
}

/// The screen over the one answer of the overview command. `None` is the answer not yet here; the call that failed as
/// a whole, or in every part, is an error of the screen. `stale` says why the last refresh failed.
pub fn screen_of(
    answer: Option<Result<&Overview, &'static str>>,
    stale: Option<&'static str>,
    locale: Locale,
) -> OverviewView {
    let overview = match answer {
        None => return OverviewView::Loading,
        Some(Err(message)) => return OverviewView::Error(message),
        Some(Ok(overview)) => overview,
    };
    let failures = failures_of(overview);
    if let Some(Some(first)) = failures.first()
        && failures.iter().all(Option::is_some)
    {
        return OverviewView::Error(part_text(first, locale));
    }
    match verdict_of(overview, locale) {
        VerdictView::FirstStart(sentence) => OverviewView::FirstStart { sentence, stale },
        VerdictView::Ready(verdict) => {
            OverviewView::Ready(Box::new(page_of(overview, verdict, stale, locale)))
        }
    }
}

#[cfg(test)]
mod tests {
    use vitals_ipc::{
        CommandErrorKind, DisksPart, NetworkPart, PartId, RunnerCount, SensorPoint, SensorsPart,
        SystemVolume, Tone, Trend,
    };

    use super::*;
    use crate::views::readings::ReadingView;

    const EN: Locale = Locale::En;
    const RU: Locale = Locale::Ru;
    const GIB: u64 = 1024 * 1024 * 1024;
    const CHECKED_AT: i64 = 1_765_000_000;

    fn failed<T>(kind: CommandErrorKind) -> Part<T> {
        Err(body(kind))
    }

    fn body(kind: CommandErrorKind) -> CommandErrorBody {
        CommandErrorBody {
            kind,
            message: "raw".to_owned(),
        }
    }

    /// Thirty days, quiet but for one failure 12 days ago and another 20 days ago; the oldest two have no record.
    fn errors() -> ErrorsPart {
        let mut strip = vec![Some(0); 30];
        strip[0] = None;
        strip[1] = None;
        strip[29 - 20] = Some(1);
        strip[29 - 12] = Some(1);
        ErrorsPart {
            days_without_crash: Some(12),
            has_history: true,
            crash_like: 2,
            strip,
            recent: 0,
            tone: Some(Tone::Ok),
        }
    }

    fn disks(volume: Option<SystemVolume>) -> DisksPart {
        DisksPart {
            volume,
            tone: Some(Tone::Ok),
            is_low: false,
            usage: None,
        }
    }

    fn sensors() -> SensorsPart {
        let trend = Trend { slots: Vec::new() };
        SensorsPart {
            sample: Some(SensorPoint {
                time: 400,
                cpu_load_pct: Some(12.0),
                cpu_mhz: None,
                ram_used_pct: Some(41.0),
                gpu_temp_c: Some(55.0),
                gpu_load_pct: None,
                gpu_power_w: None,
                cpu_temp_c: Some(46.0),
            }),
            tone: Some(Tone::Ok),
            cpu_tone: Some(Tone::Ok),
            gpu_tone: Some(Tone::Ok),
            ram_total_bytes: None,
            cpu_temp: trend.clone(),
            cpu_load: trend.clone(),
            gpu_temp: trend.clone(),
            ram: trend,
        }
    }

    /// An answer in which every part reads well and nothing asks for attention.
    fn quiet() -> Overview {
        Overview {
            errors: Ok(errors()),
            disks: Ok(disks(Some(SystemVolume {
                letter: "C".to_owned(),
                free_bytes: 50 * GIB,
                total_bytes: 200 * GIB,
                used_pct: 75,
            }))),
            runners: Some(Ok(RunnersPart {
                counted: Some(RunnerCount {
                    online: 2,
                    total: 3,
                }),
                is_docker_running: true,
                tone: Some(Tone::Ok),
            })),
            sensors: Ok(sensors()),
            startup: Ok(StartupPart {
                listed: 3,
                starting: 2,
                heavy: 1,
                tone: Some(Tone::Todo),
            }),
            updates: Ok(UpdatesPart {
                pending: 4,
                is_busy: false,
                checked_at: Some(CHECKED_AT),
                no_winget: false,
                tone: Some(Tone::Todo),
            }),
            network: Ok(NetworkPart {
                internet: Some(vitals_ipc::Probe {
                    avg_ms: Some(26.0),
                    loss_pct: 0.0,
                    jitter_ms: None,
                }),
                tone: None,
                trend: Trend { slots: Vec::new() },
            }),
            optimize: Ok(OptimizePart {
                todo: 2,
                held: 1,
                offered: 3,
                tone: Some(Tone::Todo),
            }),
            attention: Vec::new(),
            checked_at: CHECKED_AT,
            uptime_seconds: 3600,
        }
    }

    /// The answer of a PC where nothing has been read yet.
    fn first_start() -> Overview {
        let mut overview = quiet();
        overview.errors = Ok(ErrorsPart {
            has_history: false,
            ..errors()
        });
        overview.sensors = Ok(SensorsPart {
            sample: None,
            ..sensors()
        });
        overview.network = Ok(NetworkPart {
            internet: None,
            tone: None,
            trend: Trend { slots: Vec::new() },
        });
        overview
    }

    fn fail_all(overview: &mut Overview) {
        overview.errors = failed(CommandErrorKind::Storage);
        overview.disks = failed(CommandErrorKind::Io);
        overview.runners = Some(failed(CommandErrorKind::Io));
        overview.sensors = failed(CommandErrorKind::Io);
        overview.startup = failed(CommandErrorKind::Io);
        overview.updates = failed(CommandErrorKind::Io);
        overview.network = failed(CommandErrorKind::Io);
        overview.optimize = failed(CommandErrorKind::Io);
    }

    fn page(overview: &Overview, locale: Locale) -> Page {
        match screen_of(Some(Ok(overview)), None, locale) {
            OverviewView::Ready(page) => *page,
            other => panic!("not ready: {other:?}"),
        }
    }

    fn facts(rest: &Rest) -> Vec<(Module, Result<&str, &'static str>)> {
        rest.facts
            .iter()
            .map(|fact| (fact.module, fact.value.as_deref().map_err(|error| *error)))
            .collect()
    }

    fn date_before_check(days: u64, locale: Locale) -> String {
        let today = format::local_time(CHECKED_AT).expect("a time").date();
        format::date(today - Days::new(days), locale)
    }

    #[test]
    fn the_screen_loads_without_an_answer_and_fails_with_the_message_of_the_call() {
        assert_eq!(screen_of(None, None, EN), OverviewView::Loading);
        assert_eq!(
            screen_of(Some(Err("down")), None, EN),
            OverviewView::Error("down")
        );
    }

    #[test]
    fn the_screen_fails_with_the_first_text_when_every_part_failed() {
        let mut overview = quiet();
        fail_all(&mut overview);
        let error = OverviewView::Error(EN.texts().common.storage);
        assert_eq!(screen_of(Some(Ok(&overview)), None, EN), error);
        overview.runners = None;
        assert_eq!(screen_of(Some(Ok(&overview)), None, EN), error);
    }

    #[test]
    fn a_first_start_says_so_and_keeps_the_error_of_a_refresh() {
        let sentence = EN.texts().advice.first_start;
        assert_eq!(
            screen_of(Some(Ok(&first_start())), None, EN),
            OverviewView::FirstStart {
                sentence,
                stale: None
            }
        );
        assert_eq!(
            screen_of(Some(Ok(&first_start())), Some("late"), EN),
            OverviewView::FirstStart {
                sentence,
                stale: Some("late")
            }
        );
    }

    #[test]
    fn a_ready_page_keeps_the_error_of_a_refresh() {
        assert_eq!(page(&quiet(), EN).stale, None);
        let OverviewView::Ready(stale) = screen_of(Some(Ok(&quiet())), Some("late"), EN) else {
            panic!("not ready");
        };
        assert_eq!(stale.stale, Some("late"));
    }

    #[test]
    fn a_ready_page_holds_the_verdict_and_the_blocks_around_it() {
        let ready = page(&quiet(), EN);
        assert_eq!(ready.verdict.mood, Mood::Calm);
        assert_eq!(ready.todo_title, EN.texts().overview.todo_calm_title);
        assert_eq!(ready.todo, todo_of(&quiet(), EN));
        assert_eq!(ready.readings, readings_of(&quiet(), EN));
        assert!(matches!(ready.usage, Ok(Some(_))));
        assert_eq!(ready.failed, None);
    }

    #[test]
    fn an_alarmed_or_partial_page_titles_the_list_as_things_to_do() {
        let mut alarmed = quiet();
        alarmed.errors = Ok(ErrorsPart {
            recent: 1,
            tone: Some(Tone::Warn),
            ..errors()
        });
        alarmed.attention = vec![PartId::Errors];
        assert_eq!(page(&alarmed, EN).todo_title, "What to do");
        let mut partial = quiet();
        partial.network = failed(CommandErrorKind::Io);
        assert_eq!(page(&partial, EN).todo_title, "What to do");
    }

    #[test]
    fn failed_parts_are_counted_and_their_blocks_say_why() {
        let mut overview = quiet();
        overview.errors = failed(CommandErrorKind::Storage);
        overview.disks = failed(CommandErrorKind::Io);
        overview.sensors = failed(CommandErrorKind::Io);
        overview.startup = failed(CommandErrorKind::Storage);
        let ready = page(&overview, EN);
        let texts = &EN.texts().common;
        assert_eq!(ready.failed.as_deref(), Some("4 sections did not answer"));
        assert_eq!(ready.usage, Err(texts.unexpected));
        assert_eq!(ready.rest.strip, Err(texts.storage));
        assert_eq!(
            facts(&ready.rest),
            [
                (Module::Runners, Ok("2 of 3 online")),
                (Module::Startup, Err(texts.storage)),
                (Module::Updates, Ok("4 waiting")),
                (Module::Optimize, Ok("1 of 3 in place")),
            ]
        );
        assert_eq!(
            ready.readings[0].view,
            ReadingView::Missing(texts.unexpected)
        );
    }

    #[test]
    fn one_part_that_answered_keeps_the_page() {
        let mut overview = quiet();
        fail_all(&mut overview);
        overview.disks = quiet().disks;
        let ready = page(&overview, EN);
        assert_eq!(ready.failed.as_deref(), Some("7 sections did not answer"));
        assert!(matches!(ready.usage, Ok(Some(_))));
    }

    #[test]
    fn the_strip_counts_the_failures_and_dates_the_last_one() {
        let strip = page(&quiet(), EN).rest.strip.expect("a strip");
        assert_eq!(strip.title, "Failures in 30 days: 2");
        assert_eq!(
            strip.last,
            Some(format!("last on {}", date_before_check(12, EN)))
        );
        assert_eq!(strip.days.len(), 30);
        assert_eq!(strip.days[0], Day::Unrecorded);
        assert_eq!(strip.days[2], Day::Quiet);
        assert_eq!(strip.days[17], Day::Failed);
        let russian = page(&quiet(), RU).rest.strip.expect("a strip");
        assert_eq!(russian.title, "Сбои за 30 дней: 2");
        assert_eq!(
            russian.last,
            Some(format!("последний {}", date_before_check(12, RU)))
        );
    }

    #[test]
    fn a_strip_without_a_failure_dates_none() {
        let mut overview = quiet();
        overview.errors = Ok(ErrorsPart {
            crash_like: 0,
            strip: vec![Some(0); 30],
            ..errors()
        });
        let strip = page(&overview, EN).rest.strip.expect("a strip");
        assert_eq!(strip.title, "Failures in 30 days: 0");
        assert_eq!(strip.last, None);
    }

    #[test]
    fn errors_without_history_have_no_strip() {
        let mut overview = quiet();
        overview.errors = Ok(ErrorsPart {
            has_history: false,
            ..errors()
        });
        assert_eq!(
            page(&overview, EN).rest.strip,
            Err(EN.texts().overview.no_history)
        );
    }

    #[test]
    fn the_rest_reads_the_runners_startup_updates_and_settings() {
        assert_eq!(
            facts(&page(&quiet(), EN).rest),
            [
                (Module::Runners, Ok("2 of 3 online")),
                (Module::Startup, Ok("1 with high impact")),
                (Module::Updates, Ok("4 waiting")),
                (Module::Optimize, Ok("1 of 3 in place")),
            ]
        );
        let mut overview = quiet();
        overview.runners = None;
        assert_eq!(page(&overview, EN).rest.facts.len(), 3);
    }

    #[test]
    fn the_rest_says_why_nothing_was_counted() {
        let mut overview = quiet();
        overview.runners = Some(Ok(RunnersPart {
            counted: None,
            is_docker_running: false,
            tone: None,
        }));
        overview.startup = Ok(StartupPart {
            listed: 0,
            starting: 0,
            heavy: 0,
            tone: None,
        });
        overview.updates = Ok(UpdatesPart {
            pending: 0,
            is_busy: false,
            checked_at: None,
            no_winget: false,
            tone: None,
        });
        overview.optimize = Ok(OptimizePart {
            todo: 0,
            held: 0,
            offered: 0,
            tone: None,
        });
        let missing = EN.texts().common.missing;
        assert_eq!(
            facts(&page(&overview, EN).rest),
            [
                (Module::Runners, Ok("Not checked: Docker is off")),
                (Module::Startup, Ok(missing)),
                (Module::Updates, Ok(EN.texts().updates.never_checked)),
                (Module::Optimize, Ok(missing)),
            ]
        );
    }

    #[test]
    fn a_drive_that_was_not_found_has_no_bar() {
        let mut overview = quiet();
        overview.disks = Ok(disks(None));
        assert_eq!(page(&overview, EN).usage, Ok(None));
    }

    #[test]
    fn a_failed_part_says_what_its_kind_means() {
        let texts = &EN.texts().common;
        assert_eq!(
            part_text(&body(CommandErrorKind::Storage), EN),
            texts.storage
        );
        assert_eq!(part_text(&body(CommandErrorKind::Io), EN), texts.unexpected);
        assert_eq!(
            part_text(&body(CommandErrorKind::Invalid), EN),
            texts.unexpected
        );
        assert_eq!(
            part_text(&body(CommandErrorKind::Storage), RU),
            RU.texts().common.storage
        );
    }
}
