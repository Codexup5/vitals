//! The verdict of the overview and the list of what to do as data. The cause is the first part of the core's attention
//! list; nothing unmeasured is named, and every button only opens a section or reads the overview again.

use vitals_ipc::{
    DisksPart, ErrorsPart, Overview, PartId, Probe, RunnerCount, Section, SystemVolume, Tone,
};

use super::network::probe_value;
use super::sensors::{celsius, percent};
use crate::format;
use crate::i18n::Locale;

/// The most rows of what to do
const ROWS: usize = 3;

/// How the verdict is filled: something is wrong now, all is well, or not all is known
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Alarm,
    Calm,
    Neutral,
}

impl Mood {
    /// The value of `data-mood`, by which the styles fill the block
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Mood::Alarm => "alarm",
            Mood::Calm => "calm",
            Mood::Neutral => "neutral",
        }
    }
}

/// The main button of the verdict
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Action {
    pub label: &'static str,
    /// `None`: it reads the overview again
    pub section: Option<Section>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    pub mood: Mood,
    pub eyebrow: Option<&'static str>,
    pub headline: String,
    pub sentence: String,
    pub action: Action,
    /// What the action gives back; only a drive with something to free says it
    pub gain: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerdictView {
    /// Nothing has been read yet, so there is nothing to judge
    FirstStart(&'static str),
    Ready(Verdict),
}

/// A row of what to do
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Todo {
    /// The figure of the row; `None` where nothing counts it
    pub gain: Option<String>,
    pub title: String,
    pub note: String,
    pub button: &'static str,
    pub section: Section,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Card {
    Cpu,
    Gpu,
}

struct Hot {
    card: Card,
    tone: Tone,
    temperature: String,
}

/// What a part of the attention list is about
enum Cause<'a> {
    Errors(&'a ErrorsPart),
    Disks(&'a DisksPart),
    Runners(RunnerCount),
    Sensors(Hot),
    Network(&'a Probe),
}

/// The hot cards, a danger before a warning and the processor before the graphics card.
fn hot_cards(overview: &Overview) -> Vec<Hot> {
    let Ok(part) = &overview.sensors else {
        return Vec::new();
    };
    let Some(sample) = part.sample else {
        return Vec::new();
    };
    let mut hot: Vec<Hot> = [
        (Card::Cpu, part.cpu_tone, sample.cpu_temp_c),
        (Card::Gpu, part.gpu_tone, sample.gpu_temp_c),
    ]
    .into_iter()
    .filter_map(|(card, tone, value)| {
        Some(Hot {
            card,
            tone: tone.filter(|tone| tone.is_attention())?,
            temperature: celsius(value?),
        })
    })
    .collect();
    hot.sort_by_key(|hot| hot.tone != Tone::Danger);
    hot
}

/// The cause a part of the attention list names, with the tone of the part. Startup, updates and settings are things
/// to do and never a cause.
fn cause_of(overview: &Overview, part: PartId) -> Option<(Cause<'_>, Option<Tone>)> {
    match part {
        PartId::Errors => {
            let errors = overview.errors.as_ref().ok()?;
            Some((Cause::Errors(errors), errors.tone))
        }
        PartId::Disks => {
            let disks = overview.disks.as_ref().ok()?;
            Some((Cause::Disks(disks), disks.tone))
        }
        PartId::Runners => {
            let runners = overview.runners.as_ref()?.as_ref().ok()?;
            Some((Cause::Runners(runners.counted?), runners.tone))
        }
        PartId::Sensors => {
            let tone = overview.sensors.as_ref().ok()?.tone;
            let hot = hot_cards(overview).into_iter().next()?;
            Some((Cause::Sensors(hot), tone))
        }
        PartId::Network => {
            let network = overview.network.as_ref().ok()?;
            Some((Cause::Network(network.internet.as_ref()?), network.tone))
        }
        PartId::Startup | PartId::Updates | PartId::Optimize => None,
    }
}

const fn silent(count: RunnerCount) -> u32 {
    count.total.saturating_sub(count.online)
}

/// The volume that is short of free space.
fn low_volume(part: &DisksPart) -> Option<&SystemVolume> {
    part.volume.as_ref().filter(|_| part.is_low)
}

/// The days since the newest crash-like event of the strip, programs included: the crash streak counts the falls of
/// Windows alone, so it can be older. `None` where the strip has no event.
pub fn days_since_failure(part: &ErrorsPart) -> Option<u32> {
    let back = part
        .strip
        .iter()
        .rev()
        .position(|day| day.is_some_and(|count| count > 0))?;
    u32::try_from(back).ok()
}

fn is_failure_today(part: &ErrorsPart) -> bool {
    part.days_without_crash == Some(0) || days_since_failure(part) == Some(0)
}

fn headline_of(cause: &Cause<'_>, locale: Locale) -> String {
    let texts = &locale.texts().advice;
    match cause {
        Cause::Errors(part) if is_failure_today(part) => texts.failure_today.to_owned(),
        Cause::Errors(part) => (texts.failures_week)(part.recent),
        Cause::Disks(part) => space_cause(part).map_or_else(
            || texts.drive_attention.to_owned(),
            |volume| (texts.disk_low)(&volume.letter),
        ),
        Cause::Runners(count) => (texts.runners_silent)(silent(*count), count.total),
        Cause::Sensors(hot) => match hot.card {
            Card::Cpu => texts.cpu_hot.to_owned(),
            Card::Gpu => texts.gpu_hot.to_owned(),
        },
        Cause::Network(probe) if probe.avg_ms.is_none() => texts.no_reply.to_owned(),
        Cause::Network(probe) => (texts.line_loses)(&percent(probe.loss_pct)),
    }
}

/// The measured facts behind a cause, as sentences.
fn facts_of(cause: &Cause<'_>, tone: Option<Tone>, locale: Locale) -> Vec<String> {
    let texts = &locale.texts().advice;
    match cause {
        Cause::Errors(part) if is_failure_today(part) => vec![(texts.week_total)(part.recent)],
        Cause::Errors(part) => days_since_failure(part)
            .map(texts.last_failure)
            .into_iter()
            .collect(),
        Cause::Disks(part) => {
            let low = low_volume(part);
            // Low space only warns, so a danger or a drive that is not low is the health of a drive
            let fault =
                (low.is_none() || tone == Some(Tone::Danger)).then(|| texts.drive_fault.to_owned());
            let space = low.map(|volume| {
                (texts.free_of)(
                    &format::bytes(volume.free_bytes, locale),
                    &format::bytes(volume.total_bytes, locale),
                )
            });
            fault.into_iter().chain(space).collect()
        }
        Cause::Runners(count) => vec![(texts.github_online)(count.online, count.total)],
        Cause::Sensors(hot) => vec![(texts.reads_now)(&hot.temperature)],
        Cause::Network(probe) if probe.avg_ms.is_none() => vec![texts.probe_unanswered.to_owned()],
        Cause::Network(probe) => {
            vec![(texts.average_reply)(&probe_value(Some(probe), locale))]
        }
    }
}

fn action_of(cause: &Cause<'_>, locale: Locale) -> Action {
    let texts = &locale.texts().advice;
    let (label, section) = match cause {
        Cause::Errors(_) => (texts.see_errors, Section::Errors),
        Cause::Disks(part) if space_cause(part).is_some() => (texts.free_space, Section::Disks),
        Cause::Disks(_) => (texts.open_disks, Section::Disks),
        Cause::Runners(_) => (texts.open_runners, Section::Runners),
        Cause::Sensors(_) => (texts.open_sensors, Section::Sensors),
        Cause::Network(_) => (texts.open_network, Section::Network),
    };
    Action {
        label,
        section: Some(section),
    }
}

/// The bytes the safe cleanup candidates hold, when there are any, and whether the cleanup may free less.
fn reclaim_of(part: &DisksPart) -> Option<(u64, bool)> {
    part.usage
        .filter(|usage| usage.reclaim_bytes > 0)
        .map(|usage| (usage.reclaim_bytes, usage.is_upper_bound))
}

fn gain_of(cause: &Cause<'_>, locale: Locale) -> Option<String> {
    let Cause::Disks(part) = cause else {
        return None;
    };
    space_cause(part)?;
    let (bytes, is_upper_bound) = reclaim_of(part)?;
    let texts = &locale.texts().advice;
    let line = if is_upper_bound {
        texts.gain_up_to
    } else {
        texts.gain_about
    };
    Some(line(&format::bytes(bytes, locale)))
}

fn has_failed(overview: &Overview) -> bool {
    overview.errors.is_err()
        || overview.disks.is_err()
        || overview.runners.as_ref().is_some_and(Result::is_err)
        || overview.sensors.is_err()
        || overview.startup.is_err()
        || overview.updates.is_err()
        || overview.network.is_err()
        || overview.optimize.is_err()
}

/// The sensors or the network answered without a fresh reading: after a start the collector has not come round yet.
fn lacks_readings(overview: &Overview) -> bool {
    overview
        .sensors
        .as_ref()
        .is_ok_and(|part| part.sample.is_none())
        || overview
            .network
            .as_ref()
            .is_ok_and(|part| part.internet.is_none())
}

/// A part failed, or one answered and nothing says how it is.
fn is_partial(overview: &Overview) -> bool {
    has_failed(overview)
        || lacks_readings(overview)
        || overview
            .disks
            .as_ref()
            .is_ok_and(|part| part.tone.is_none())
}

/// No history, no sensor or network sample and nothing on the attention list. A failed part is not a first start: it
/// is said.
fn is_first_start(overview: &Overview) -> bool {
    overview.attention.is_empty()
        && !has_failed(overview)
        && overview.errors.as_ref().is_ok_and(|part| !part.has_history)
        && overview
            .sensors
            .as_ref()
            .is_ok_and(|part| part.sample.is_none())
        && overview
            .network
            .as_ref()
            .is_ok_and(|part| part.internet.is_none())
}

/// What is said of everything but the cause: that it works, or the hot cards the cause does not name.
fn rest_of(overview: &Overview, named: Option<Card>, works: &str, locale: Locale) -> String {
    let texts = &locale.texts().advice;
    let hot: Vec<String> = hot_cards(overview)
        .into_iter()
        .filter(|hot| Some(hot.card) != named)
        .map(|hot| match hot.card {
            Card::Cpu => (texts.cpu_hot_at)(&hot.temperature),
            Card::Gpu => (texts.gpu_hot_at)(&hot.temperature),
        })
        .collect();
    if hot.is_empty() {
        works.to_owned()
    } else {
        hot.join(" ")
    }
}

fn alarm(overview: &Overview, cause: &Cause<'_>, tone: Option<Tone>, locale: Locale) -> Verdict {
    let texts = &locale.texts().advice;
    let named = match cause {
        Cause::Sensors(hot) => Some(hot.card),
        _ => None,
    };
    let is_alone = overview.attention.len() == 1 && !is_partial(overview);
    let rest = is_alone.then(|| rest_of(overview, named, texts.rest_works, locale));
    let sentence: Vec<String> = rest
        .into_iter()
        .chain(facts_of(cause, tone, locale))
        .collect();
    Verdict {
        mood: Mood::Alarm,
        eyebrow: Some(if tone == Some(Tone::Danger) {
            texts.problem
        } else {
            texts.needs_attention
        }),
        headline: headline_of(cause, locale),
        sentence: sentence.join(" "),
        action: action_of(cause, locale),
        gain: gain_of(cause, locale),
    }
}

/// A verdict with no cause: its only button reads the overview again.
fn quiet_verdict(mood: Mood, headline: &str, sentence: String, locale: Locale) -> Verdict {
    Verdict {
        mood,
        eyebrow: None,
        headline: headline.to_owned(),
        sentence,
        action: Action {
            label: locale.texts().menu.check_again,
            section: None,
        },
        gain: None,
    }
}

fn calm(overview: &Overview, locale: Locale) -> Verdict {
    let texts = &locale.texts().advice;
    let days = overview
        .errors
        .as_ref()
        .ok()
        .and_then(days_since_failure)
        .map(texts.days_calm);
    let free = overview
        .disks
        .as_ref()
        .ok()
        .and_then(|part| part.volume.as_ref())
        .map(|volume| (texts.free_on)(&format::bytes(volume.free_bytes, locale), &volume.letter));
    let sentence: Vec<String> = [rest_of(overview, None, texts.all_works, locale)]
        .into_iter()
        .chain(days)
        .chain(free)
        .collect();
    quiet_verdict(Mood::Calm, texts.all_well, sentence.join(" "), locale)
}

/// The verdict over the overview: alarmed by the first cause the core lists, neutral while not all is known, calm
/// otherwise.
pub fn verdict_of(overview: &Overview, locale: Locale) -> VerdictView {
    let texts = &locale.texts().advice;
    if is_first_start(overview) {
        return VerdictView::FirstStart(texts.first_start);
    }
    let listed = overview
        .attention
        .iter()
        .find_map(|part| cause_of(overview, *part));
    VerdictView::Ready(match listed {
        Some((cause, tone)) => alarm(overview, &cause, tone, locale),
        None if is_partial(overview) => {
            let sentence = if has_failed(overview) {
                texts.answered_well
            } else if lacks_readings(overview) {
                texts.readings_missing
            } else {
                texts.drives_unknown
            };
            quiet_verdict(
                Mood::Neutral,
                texts.not_everything,
                sentence.to_owned(),
                locale,
            )
        }
        None => calm(overview, locale),
    })
}

/// The row that frees the space of the cleanup candidates on `letter`.
fn space_todo(letter: &str, part: &DisksPart, note: String, locale: Locale) -> Todo {
    let texts = &locale.texts().advice;
    let gain = reclaim_of(part).map(|(bytes, is_upper_bound)| {
        let size = format::bytes(bytes, locale);
        if is_upper_bound {
            (locale.texts().usage.up_to)(&size)
        } else {
            size
        }
    });
    Todo {
        gain,
        title: (texts.free_up)(letter),
        note,
        button: texts.open,
        section: Section::Disks,
    }
}

/// The volume whose row of the attention list is already about its space.
fn space_cause(part: &DisksPart) -> Option<&SystemVolume> {
    low_volume(part).filter(|_| part.tone != Some(Tone::Danger))
}

fn cause_todo(cause: &Cause<'_>, locale: Locale) -> Todo {
    let texts = &locale.texts().advice;
    let row = |gain, title: String, note, section| Todo {
        gain,
        title,
        note,
        button: texts.open,
        section,
    };
    let headline = headline_of(cause, locale);
    match cause {
        Cause::Errors(part) => row(
            Some(part.recent.to_string()),
            texts.see_failures.to_owned(),
            headline,
            Section::Errors,
        ),
        Cause::Disks(part) => match space_cause(part) {
            Some(volume) => {
                let note = if reclaim_of(part).is_some() {
                    texts.temporary_files.to_owned()
                } else {
                    (texts.free_of)(
                        &format::bytes(volume.free_bytes, locale),
                        &format::bytes(volume.total_bytes, locale),
                    )
                };
                space_todo(&volume.letter, part, note, locale)
            }
            None => row(
                None,
                texts.check_drives.to_owned(),
                texts.drive_fault.to_owned(),
                Section::Disks,
            ),
        },
        Cause::Runners(count) => row(
            Some(silent(*count).to_string()),
            (texts.bring_back)(silent(*count)),
            (texts.github_online)(count.online, count.total),
            Section::Runners,
        ),
        Cause::Sensors(hot) => row(
            Some(hot.temperature.clone()),
            match hot.card {
                Card::Cpu => texts.cool_cpu,
                Card::Gpu => texts.cool_gpu,
            }
            .to_owned(),
            headline,
            Section::Sensors,
        ),
        Cause::Network(probe) => row(
            probe.avg_ms.map(|_| percent(probe.loss_pct)),
            texts.check_line.to_owned(),
            headline,
            Section::Network,
        ),
    }
}

fn startup_todo(overview: &Overview, locale: Locale) -> Option<Todo> {
    let texts = &locale.texts().advice;
    let heavy = overview.startup.as_ref().ok()?.heavy;
    (heavy > 0).then(|| Todo {
        gain: Some(heavy.to_string()),
        title: texts.trim_startup.to_owned(),
        note: (texts.slow_start)(heavy),
        button: texts.choose,
        section: Section::Startup,
    })
}

fn updates_todo(overview: &Overview, locale: Locale) -> Option<Todo> {
    let texts = &locale.texts().advice;
    let pending = overview.updates.as_ref().ok()?.pending;
    (pending > 0).then(|| Todo {
        gain: Some(pending.to_string()),
        title: (texts.update_programs)(pending),
        note: texts.winget_installs.to_owned(),
        button: texts.update,
        section: Section::Updates,
    })
}

fn settings_todo(overview: &Overview, locale: Locale) -> Option<Todo> {
    let texts = &locale.texts().advice;
    let todo = overview.optimize.as_ref().ok()?.todo;
    (todo > 0).then(|| Todo {
        gain: Some(todo.to_string()),
        title: (texts.apply_settings)(todo),
        note: texts.settings_waiting.to_owned(),
        button: texts.look,
        section: Section::Optimize,
    })
}

/// The space that can be freed, unless the row of a low drive already offers it.
fn reclaim_todo(overview: &Overview, locale: Locale) -> Option<Todo> {
    let part = overview.disks.as_ref().ok()?;
    if overview.attention.contains(&PartId::Disks) && space_cause(part).is_some() {
        return None;
    }
    reclaim_of(part)?;
    let volume = part.volume.as_ref()?;
    let note = locale.texts().advice.temporary_files.to_owned();
    Some(space_todo(&volume.letter, part, note, locale))
}

/// What to do, at most [`ROWS`] rows: the parts of the attention list in the core's order, the heavy startup programs,
/// the updates, the settings to apply, then the space that can be freed. A failed part has no row.
pub fn todo_of(overview: &Overview, locale: Locale) -> Vec<Todo> {
    overview
        .attention
        .iter()
        .filter_map(|part| cause_of(overview, *part))
        .map(|(cause, _)| cause_todo(&cause, locale))
        .chain(startup_todo(overview, locale))
        .chain(updates_todo(overview, locale))
        .chain(settings_todo(overview, locale))
        .chain(reclaim_todo(overview, locale))
        .take(ROWS)
        .collect()
}

#[cfg(test)]
mod tests {
    use vitals_ipc::{
        CommandErrorBody, CommandErrorKind, DiskUsage, NetworkPart, OptimizePart, Part,
        RunnersPart, SensorPoint, SensorsPart, StartupPart, Trend, UpdatesPart,
    };

    use super::*;

    const EN: Locale = Locale::En;
    const RU: Locale = Locale::Ru;
    const GIB: u64 = 1024 * 1024 * 1024;

    fn errors(days: i64, recent: u32, tone: Tone) -> ErrorsPart {
        let mut strip = vec![Some(0); 30];
        if let Some(day) = usize::try_from(days)
            .ok()
            .and_then(|back| strip.iter_mut().rev().nth(back))
        {
            *day = Some(recent.max(1));
        }
        ErrorsPart {
            days_without_crash: Some(days),
            has_history: true,
            crash_like: recent,
            strip,
            recent,
            tone: Some(tone),
        }
    }

    fn disks(free_gib: u64, tone: Option<Tone>, reclaim_gib: u64) -> DisksPart {
        DisksPart {
            volume: Some(SystemVolume {
                letter: "C".to_owned(),
                free_bytes: free_gib * GIB,
                total_bytes: 465 * GIB,
                used_pct: 50,
            }),
            tone,
            is_low: free_gib < 50,
            usage: (reclaim_gib > 0).then(|| DiskUsage {
                system_bytes: GIB,
                code_bytes: GIB,
                files_bytes: GIB,
                reclaim_bytes: reclaim_gib * GIB,
                is_upper_bound: false,
                scanned_at: 0,
            }),
        }
    }

    fn runners(online: u32, total: u32) -> RunnersPart {
        RunnersPart {
            counted: Some(RunnerCount { online, total }),
            is_docker_running: true,
            tone: Some(if online == total {
                Tone::Ok
            } else {
                Tone::Warn
            }),
        }
    }

    fn sensors(cpu: (f64, Tone), gpu: (f64, Tone)) -> SensorsPart {
        let trend = Trend { slots: Vec::new() };
        SensorsPart {
            sample: Some(SensorPoint {
                time: 0,
                cpu_load_pct: None,
                cpu_mhz: None,
                ram_used_pct: None,
                gpu_temp_c: Some(gpu.0),
                gpu_load_pct: None,
                gpu_power_w: None,
                cpu_temp_c: Some(cpu.0),
            }),
            tone: Some(if gpu.1 == Tone::Danger { gpu.1 } else { cpu.1 }),
            cpu_tone: Some(cpu.1),
            gpu_tone: Some(gpu.1),
            ram_total_bytes: None,
            cpu_temp: trend.clone(),
            cpu_load: trend.clone(),
            gpu_temp: trend.clone(),
            ram: trend,
        }
    }

    fn cool() -> SensorsPart {
        sensors((46.0, Tone::Ok), (41.0, Tone::Ok))
    }

    fn network(avg_ms: Option<f64>, loss_pct: f64, tone: Tone) -> NetworkPart {
        NetworkPart {
            internet: Some(Probe {
                avg_ms,
                loss_pct,
                jitter_ms: None,
            }),
            tone: Some(tone),
            trend: Trend { slots: Vec::new() },
        }
    }

    fn startup(heavy: u32) -> StartupPart {
        StartupPart {
            listed: 30,
            starting: 30,
            heavy,
            tone: Some(Tone::Todo),
        }
    }

    fn updates(pending: u32) -> UpdatesPart {
        UpdatesPart {
            pending,
            is_busy: false,
            checked_at: Some(1),
            no_winget: false,
            tone: Some(Tone::Todo),
        }
    }

    fn optimize(todo: u32) -> OptimizePart {
        OptimizePart {
            todo,
            held: 0,
            offered: 36,
            tone: Some(Tone::Todo),
        }
    }

    /// Every part answered, nothing is wrong and nothing is to be done.
    fn quiet() -> Overview {
        Overview {
            errors: Ok(errors(12, 0, Tone::Ok)),
            disks: Ok(disks(210, Some(Tone::Ok), 0)),
            runners: Some(Ok(runners(3, 3))),
            sensors: Ok(cool()),
            startup: Ok(startup(0)),
            updates: Ok(updates(0)),
            network: Ok(network(Some(12.0), 0.0, Tone::Ok)),
            optimize: Ok(optimize(0)),
            attention: Vec::new(),
            checked_at: 0,
            uptime_seconds: 0,
        }
    }

    fn failed<T>() -> Part<T> {
        Err(CommandErrorBody {
            kind: CommandErrorKind::Io,
            message: String::new(),
        })
    }

    fn listed(part: PartId, overview: Overview) -> Overview {
        Overview {
            attention: vec![part],
            ..overview
        }
    }

    fn verdict(overview: &Overview, locale: Locale) -> Verdict {
        match verdict_of(overview, locale) {
            VerdictView::Ready(verdict) => verdict,
            VerdictView::FirstStart(text) => panic!("first start: {text}"),
        }
    }

    fn headline(overview: &Overview, locale: Locale) -> String {
        verdict(overview, locale).headline
    }

    fn button(label: &'static str, section: Section) -> Action {
        Action {
            label,
            section: Some(section),
        }
    }

    fn titles(overview: &Overview, locale: Locale) -> Vec<String> {
        todo_of(overview, locale)
            .into_iter()
            .map(|row| row.title)
            .collect()
    }

    fn failures(days: i64, recent: u32, tone: Tone) -> Overview {
        listed(
            PartId::Errors,
            Overview {
                errors: Ok(errors(days, recent, tone)),
                ..quiet()
            },
        )
    }

    #[test]
    fn a_failure_today_is_a_problem() {
        let found = verdict(&failures(0, 2, Tone::Danger), EN);
        assert_eq!(found.mood, Mood::Alarm);
        assert_eq!(found.eyebrow, Some("Problem"));
        assert_eq!(found.headline, "A failure today");
        assert_eq!(
            found.sentence,
            "Everything else works normally. Failures in the last 7 days: 2."
        );
        assert_eq!(found.action, button("See the errors", Section::Errors));
        assert_eq!(found.gain, None);
        assert_eq!(headline(&failures(0, 2, Tone::Danger), RU), "Сбой сегодня");
    }

    /// A program that fell four days ago: the streak of Windows is older and does not date it.
    #[test]
    fn a_fallen_program_dates_the_last_failure() {
        let mut part = errors(4, 1, Tone::Warn);
        part.days_without_crash = Some(9);
        let mut overview = failures(4, 1, Tone::Warn);
        overview.errors = Ok(part);
        assert_eq!(
            verdict(&overview, EN).sentence,
            "Everything else works normally. The last one was 4 days ago."
        );

        let mut today = errors(0, 1, Tone::Warn);
        today.days_without_crash = Some(9);
        overview.errors = Ok(today);
        let found = verdict(&overview, EN);
        assert_eq!(found.headline, "A failure today");
        assert_eq!(found.eyebrow, Some("Needs attention"));
        assert_eq!(
            found.sentence,
            "Everything else works normally. Failures in the last 7 days: 1."
        );
    }

    #[test]
    fn the_failures_of_the_week_count_in_both_languages() {
        for (count, english, russian) in [
            (1, "1 failure in 7 days", "1 сбой за 7 дней"),
            (3, "3 failures in 7 days", "3 сбоя за 7 дней"),
            (5, "5 failures in 7 days", "5 сбоев за 7 дней"),
            (11, "11 failures in 7 days", "11 сбоев за 7 дней"),
            (21, "21 failures in 7 days", "21 сбой за 7 дней"),
        ] {
            let overview = failures(2, count, Tone::Warn);
            assert_eq!(headline(&overview, EN), english);
            assert_eq!(headline(&overview, RU), russian);
        }
        let found = verdict(&failures(2, 3, Tone::Warn), RU);
        assert_eq!(found.eyebrow, Some("Нужно внимание"));
        assert_eq!(
            found.sentence,
            "Остальное работает нормально. Последний был 2 дня назад."
        );
    }

    fn drive(part: DisksPart) -> Overview {
        listed(
            PartId::Disks,
            Overview {
                disks: Ok(part),
                ..quiet()
            },
        )
    }

    #[test]
    fn a_low_drive_names_its_letter_and_the_space_to_free() {
        let overview = drive(disks(40, Some(Tone::Warn), 23));
        let found = verdict(&overview, EN);
        assert_eq!(found.headline, "Drive C is low on space");
        assert_eq!(
            found.sentence,
            "Everything else works normally. 40.0 GB free of 465.0 GB."
        );
        assert_eq!(found.action, button("Free up space", Section::Disks));
        assert_eq!(
            found.gain.as_deref(),
            Some("You can get back about 23.0 GB")
        );
        let found = verdict(&overview, RU);
        assert_eq!(found.headline, "На диске C мало места");
        assert_eq!(found.gain.as_deref(), Some("Можно вернуть около 23,0 ГБ"));
    }

    #[test]
    fn an_upper_bound_is_said_and_nothing_to_free_has_no_gain() {
        let mut part = disks(40, Some(Tone::Warn), 23);
        if let Some(usage) = part.usage.as_mut() {
            usage.is_upper_bound = true;
        }
        let overview = drive(part);
        assert_eq!(
            verdict(&overview, EN).gain.as_deref(),
            Some("You can get back up to 23.0 GB")
        );
        assert_eq!(
            todo_of(&overview, RU)[0].gain.as_deref(),
            Some("до 23,0 ГБ")
        );
        let bare = drive(disks(40, Some(Tone::Warn), 0));
        assert_eq!(verdict(&bare, EN).gain, None);
        let row = &todo_of(&bare, EN)[0];
        assert_eq!(row.gain, None);
        assert_eq!(row.note, "40.0 GB free of 465.0 GB.");
    }

    #[test]
    fn a_faulty_drive_needs_attention() {
        let overview = drive(disks(210, Some(Tone::Danger), 0));
        let found = verdict(&overview, EN);
        assert_eq!(found.eyebrow, Some("Problem"));
        assert_eq!(found.headline, "A drive needs attention");
        assert_eq!(
            found.sentence,
            "Everything else works normally. Windows reports a problem with one of the drives."
        );
        assert_eq!(found.action, button("Open Disks", Section::Disks));
        assert_eq!(headline(&overview, RU), "Диск требует внимания");
        assert_eq!(titles(&overview, EN), ["Check the drives"]);
    }

    fn silent_runners(online: u32, total: u32) -> Overview {
        listed(
            PartId::Runners,
            Overview {
                runners: Some(Ok(runners(online, total))),
                ..quiet()
            },
        )
    }

    #[test]
    fn the_silent_runners_count_in_both_languages() {
        for (online, total, english, russian) in [
            (
                2,
                3,
                "1 of 3 runners does not answer",
                "1 из 3 раннеров не отвечает",
            ),
            (
                1,
                3,
                "2 of 3 runners do not answer",
                "2 из 3 раннеров не отвечают",
            ),
            (
                0,
                1,
                "1 of 1 runner does not answer",
                "1 из 1 раннера не отвечает",
            ),
        ] {
            let overview = silent_runners(online, total);
            assert_eq!(headline(&overview, EN), english);
            assert_eq!(headline(&overview, RU), russian);
        }
        let overview = silent_runners(1, 3);
        let found = verdict(&overview, EN);
        assert_eq!(found.action, button("Open Runners", Section::Runners));
        assert_eq!(
            found.sentence,
            "Everything else works normally. GitHub reports 1 of 3 online."
        );
        assert_eq!(titles(&overview, EN), ["Bring 2 runners back"]);
        assert_eq!(titles(&overview, RU), ["Вернуть 2 раннера в сеть"]);
    }

    fn heat(part: SensorsPart) -> Overview {
        listed(
            PartId::Sensors,
            Overview {
                sensors: Ok(part),
                ..quiet()
            },
        )
    }

    #[test]
    fn a_hot_processor_and_a_hot_card_are_named() {
        let cpu = heat(sensors((92.0, Tone::Warn), (41.0, Tone::Ok)));
        let found = verdict(&cpu, EN);
        assert_eq!(found.headline, "The CPU is hot");
        assert_eq!(
            found.sentence,
            "Everything else works normally. It reads 92 °C now."
        );
        assert_eq!(found.action, button("Open Sensors", Section::Sensors));
        assert_eq!(headline(&cpu, RU), "Процессор греется");

        let gpu = heat(sensors((46.0, Tone::Ok), (91.0, Tone::Danger)));
        assert_eq!(headline(&gpu, EN), "The graphics card is hot");
        assert_eq!(headline(&gpu, RU), "Видеокарта греется");
        assert_eq!(todo_of(&gpu, EN)[0].gain.as_deref(), Some("91 °C"));

        let both = heat(sensors((86.0, Tone::Warn), (91.0, Tone::Danger)));
        let found = verdict(&both, EN);
        assert_eq!(found.headline, "The graphics card is hot");
        assert_eq!(found.sentence, "The CPU is hot: 86 °C. It reads 91 °C now.");
    }

    fn line(part: NetworkPart) -> Overview {
        listed(
            PartId::Network,
            Overview {
                network: Ok(part),
                ..quiet()
            },
        )
    }

    #[test]
    fn the_network_says_no_reply_or_the_share_it_loses() {
        let silent = line(network(None, 100.0, Tone::Danger));
        assert_eq!(headline(&silent, EN), "The internet does not reply");
        assert_eq!(headline(&silent, RU), "Интернет не отвечает");
        assert_eq!(todo_of(&silent, EN)[0].gain, None);

        let lossy = line(network(Some(30.0), 4.0, Tone::Warn));
        let found = verdict(&lossy, EN);
        assert_eq!(found.headline, "The line loses 4 % of packets");
        assert_eq!(
            found.sentence,
            "Everything else works normally. The average reply takes 30.0 ms."
        );
        assert_eq!(found.action, button("Open Network", Section::Network));
        assert_eq!(headline(&lossy, RU), "Линия теряет 4 % пакетов");
        assert_eq!(todo_of(&lossy, EN)[0].gain.as_deref(), Some("4 %"));
    }

    #[test]
    fn the_first_of_two_causes_leads_and_the_rest_is_not_called_well() {
        let overview = Overview {
            disks: Ok(disks(40, Some(Tone::Warn), 0)),
            network: Ok(network(None, 100.0, Tone::Danger)),
            attention: vec![PartId::Network, PartId::Disks],
            ..quiet()
        };
        let found = verdict(&overview, EN);
        assert_eq!(found.headline, "The internet does not reply");
        assert_eq!(found.sentence, "The last check got no answer.");
        assert_eq!(
            titles(&overview, EN),
            ["Check the connection", "Free up space on drive C"]
        );
    }

    #[test]
    fn a_failed_part_makes_the_verdict_neutral() {
        let overview = Overview {
            updates: failed(),
            ..quiet()
        };
        let found = verdict(&overview, EN);
        assert_eq!(found.mood, Mood::Neutral);
        assert_eq!(found.eyebrow, None);
        assert_eq!(found.headline, "Not everything answered");
        assert_eq!(found.sentence, "No problems in the sections that answered.");
        assert_eq!(
            found.action,
            Action {
                label: "Check again",
                section: None,
            }
        );
        assert_eq!(headline(&overview, RU), "Ответили не все разделы");
        let runners = Overview {
            runners: Some(failed()),
            ..quiet()
        };
        assert_eq!(verdict(&runners, EN).mood, Mood::Neutral);
    }

    #[test]
    fn a_failed_part_beside_a_cause_keeps_the_alarm_without_the_rest() {
        let overview = Overview {
            updates: failed(),
            ..drive(disks(40, Some(Tone::Warn), 0))
        };
        let found = verdict(&overview, EN);
        assert_eq!(found.mood, Mood::Alarm);
        assert_eq!(found.sentence, "40.0 GB free of 465.0 GB.");
    }

    #[test]
    fn drives_of_unknown_health_are_not_called_well() {
        let overview = Overview {
            disks: Ok(disks(210, None, 0)),
            ..quiet()
        };
        let found = verdict(&overview, EN);
        assert_eq!(found.mood, Mood::Neutral);
        assert_eq!(found.sentence, "The health of the drives is unknown.");
    }

    #[test]
    fn a_quiet_pc_is_calm() {
        let found = verdict(&quiet(), EN);
        assert_eq!(found.mood, Mood::Calm);
        assert_eq!(found.eyebrow, None);
        assert_eq!(found.headline, "All is well");
        assert_eq!(
            found.sentence,
            "Everything works normally. 12 days without failures. 210.0 GB free on drive C."
        );
        assert_eq!(found.action.section, None);
        assert_eq!(found.gain, None);
        let found = verdict(&quiet(), RU);
        assert_eq!(found.headline, "Всё в порядке");
        assert_eq!(found.action.label, "Проверить снова");
        assert_eq!(
            found.sentence,
            "Всё работает нормально. 12 дней без сбоев. На диске C свободно 210,0 ГБ."
        );
        assert_eq!(todo_of(&quiet(), EN), [] as [Todo; 0]);
    }

    #[test]
    fn a_hot_card_is_named_in_the_calm_verdict() {
        let overview = Overview {
            sensors: Ok(sensors((46.0, Tone::Ok), (84.0, Tone::Warn))),
            ..quiet()
        };
        let found = verdict(&overview, EN);
        assert_eq!(found.mood, Mood::Calm);
        assert_eq!(
            found.sentence,
            "The graphics card is hot: 84 °C. 12 days without failures. 210.0 GB free on drive C."
        );
        assert!(
            verdict(&overview, RU)
                .sentence
                .starts_with("Видеокарта греется: 84 °C.")
        );
    }

    #[test]
    fn the_first_start_has_its_own_words() {
        let mut bare_sensors = cool();
        bare_sensors.sample = None;
        let mut bare_network = network(None, 0.0, Tone::Ok);
        bare_network.internet = None;
        let mut bare_errors = errors(0, 0, Tone::Ok);
        bare_errors.has_history = false;
        bare_errors.days_without_crash = None;
        let first = Overview {
            errors: Ok(bare_errors),
            sensors: Ok(bare_sensors),
            network: Ok(bare_network),
            ..quiet()
        };
        assert_eq!(
            verdict_of(&first, EN),
            VerdictView::FirstStart("Vitals is collecting its first readings")
        );
        assert_eq!(
            verdict_of(&first, RU),
            VerdictView::FirstStart("Vitals собирает первые показания")
        );
        let with_history = Overview {
            errors: Ok(errors(12, 0, Tone::Ok)),
            ..first.clone()
        };
        // Without a fresh reading nothing says that all is well
        let unread = verdict(&with_history, EN);
        assert_eq!(unread.mood, Mood::Neutral);
        assert_eq!(
            unread.sentence,
            "The sensors or the network have no fresh reading yet."
        );
        let with_failure = Overview {
            updates: failed(),
            ..first.clone()
        };
        assert_eq!(verdict(&with_failure, EN).mood, Mood::Neutral);
        let with_attention = Overview {
            disks: Ok(disks(40, Some(Tone::Warn), 0)),
            attention: vec![PartId::Disks],
            ..first
        };
        assert_eq!(verdict(&with_attention, EN).mood, Mood::Alarm);
    }

    #[test]
    fn heavy_startup_is_a_row_and_never_a_cause() {
        let overview = Overview {
            startup: Ok(startup(2)),
            ..quiet()
        };
        assert_eq!(verdict(&overview, EN).mood, Mood::Calm);
        assert_eq!(
            todo_of(&overview, EN),
            [Todo {
                gain: Some("2".to_owned()),
                title: "Trim the startup list".to_owned(),
                note: "2 programs slow the start down".to_owned(),
                button: "Choose",
                section: Section::Startup,
            }]
        );
    }

    fn busy() -> Overview {
        Overview {
            disks: Ok(disks(210, Some(Tone::Ok), 23)),
            startup: Ok(startup(2)),
            updates: Ok(updates(4)),
            optimize: Ok(optimize(5)),
            ..quiet()
        }
    }

    fn sections(overview: &Overview) -> Vec<Section> {
        todo_of(overview, EN)
            .into_iter()
            .map(|row| row.section)
            .collect()
    }

    #[test]
    fn the_rows_keep_their_order_and_stop_at_three() {
        assert_eq!(
            sections(&busy()),
            [Section::Startup, Section::Updates, Section::Optimize]
        );
        let fewer = Overview {
            startup: Ok(startup(0)),
            ..busy()
        };
        assert_eq!(
            sections(&fewer),
            [Section::Updates, Section::Optimize, Section::Disks]
        );
        let alarmed = Overview {
            network: Ok(network(None, 100.0, Tone::Danger)),
            errors: Ok(errors(2, 3, Tone::Warn)),
            attention: vec![PartId::Network, PartId::Errors],
            ..busy()
        };
        assert_eq!(
            sections(&alarmed),
            [Section::Network, Section::Errors, Section::Startup]
        );
    }

    #[test]
    fn the_space_of_a_low_drive_is_offered_once() {
        let overview = drive(disks(40, Some(Tone::Warn), 23));
        assert_eq!(titles(&overview, EN), ["Free up space on drive C"]);
        let faulty = drive(disks(40, Some(Tone::Danger), 23));
        assert_eq!(
            titles(&faulty, EN),
            ["Check the drives", "Free up space on drive C"]
        );
    }

    #[test]
    fn a_failed_part_has_no_row() {
        let overview = Overview {
            errors: failed(),
            disks: failed(),
            runners: Some(failed()),
            sensors: failed(),
            startup: failed(),
            updates: failed(),
            network: failed(),
            optimize: failed(),
            ..quiet()
        };
        assert_eq!(todo_of(&overview, EN), [] as [Todo; 0]);
        let one = Overview {
            startup: failed(),
            ..busy()
        };
        assert_eq!(
            sections(&one),
            [Section::Updates, Section::Optimize, Section::Disks]
        );
    }

    #[test]
    fn the_rows_count_in_both_languages() {
        for (count, english, russian) in [
            (
                1,
                [
                    "1 program slows the start down",
                    "Update 1 program",
                    "Apply 1 Windows setting",
                ],
                [
                    "1 программа замедляет запуск",
                    "Обновить 1 программу",
                    "Применить 1 настройку Windows",
                ],
            ),
            (
                2,
                [
                    "2 programs slow the start down",
                    "Update 2 programs",
                    "Apply 2 Windows settings",
                ],
                [
                    "2 программы замедляют запуск",
                    "Обновить 2 программы",
                    "Применить 2 настройки Windows",
                ],
            ),
            (
                5,
                [
                    "5 programs slow the start down",
                    "Update 5 programs",
                    "Apply 5 Windows settings",
                ],
                [
                    "5 программ замедляют запуск",
                    "Обновить 5 программ",
                    "Применить 5 настроек Windows",
                ],
            ),
        ] {
            let overview = Overview {
                startup: Ok(startup(count)),
                updates: Ok(updates(count)),
                optimize: Ok(optimize(count)),
                ..quiet()
            };
            for (locale, expected) in [(EN, english), (RU, russian)] {
                let rows = todo_of(&overview, locale);
                assert_eq!(
                    [&rows[0].note, &rows[1].title, &rows[2].title],
                    expected.each_ref()
                );
            }
        }
    }
}
