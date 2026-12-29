//! The verdict of the Disks page as data: the words, the one button, and the panel with drive C as a hundred squares
//! before and after the cleanup of what is ticked.

use std::fmt::Write as _;

use vitals_ipc::{DisksOverview, Group, ScanResult, ScanStatus, Volume};

use super::cleanup::{CleanupStage, Outcome};
use super::hardware::volume_row;
use super::lists::{is_shown, is_size_unread};
use super::ticks::{SYSTEM_DRIVE, Sum, Ticks, is_safe_default, sum_of_ticks};
use crate::format::{self, Figure};
use crate::i18n::Locale;
use crate::views::advice::Mood;

/// What the button of the verdict does
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deed {
    Scan,
    /// Asks the core what would go; nothing is deleted by it
    Clean,
    TickSafe,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerdictButton {
    pub label: &'static str,
    pub deed: Deed,
    pub is_busy: bool,
}

/// A big reading of the panel
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    pub label: &'static str,
    /// The words "up to" before the digits, when the figure is a bound
    pub up_to: Option<&'static str>,
    pub figure: Figure,
}

/// The squares of the panel as they are drawn: one path for each of the three kinds
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SquarePaths {
    pub used: String,
    pub freed: String,
    pub free: String,
}

/// Drive C as a hundred squares, a percent each, in the order used, freed, free
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Panel {
    pub label: String,
    pub caption: &'static str,
    /// The squares that stay in use
    pub lit: u8,
    /// The squares the cleanup would free
    pub green: u8,
    pub empty: u8,
    pub paths: SquarePaths,
    pub now: Reading,
    /// Absent when nothing ticked lies on the drive
    pub after: Option<Reading>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisksVerdict {
    pub mood: Mood,
    pub headline: String,
    /// Stands before the sentence
    pub warning: Option<&'static str>,
    pub sentence: String,
    /// How far the running scan is
    pub counter: Option<String>,
    /// What the finished run did
    pub report: Vec<String>,
    /// What went wrong with the last press
    pub alert: Option<&'static str>,
    pub button: Option<VerdictButton>,
    /// Absent when Windows answered nothing about drive C
    pub panel: Option<Panel>,
}

/// What the verdict is judged by
#[derive(Debug, Clone, Copy)]
pub struct VerdictInput<'a> {
    pub overview: &'a DisksOverview,
    pub status: Option<&'a ScanStatus>,
    pub ticks: &'a Ticks,
    pub stage: &'a CleanupStage,
    /// The scan was asked for and its status has not said it runs yet
    pub is_starting: bool,
}

pub fn verdict_of(input: &VerdictInput<'_>, locale: Locale) -> DisksVerdict {
    let sum = sum_of_ticks(input.ticks, input.overview.scan.as_ref());
    // a scan and a run that is over leave nothing to promise for the ticks
    let is_over = matches!(input.stage, CleanupStage::Done(_) | CleanupStage::RunFailed);
    let promised = if is_scanning(input) || is_over {
        Sum::default()
    } else {
        sum
    };
    DisksVerdict {
        panel: panel_of(&input.overview.volumes, &promised, locale),
        ..words_of(input, &sum, locale)
    }
}

fn is_scanning(input: &VerdictInput<'_>) -> bool {
    input.is_starting || input.status.is_some_and(|status| status.is_running)
}

/// The verdict without its panel; the first state that holds wins.
fn words_of(input: &VerdictInput<'_>, sum: &Sum, locale: Locale) -> DisksVerdict {
    if is_scanning(input) {
        return scanning(input, locale);
    }
    let texts = &locale.texts().disks;
    let scan = input.overview.scan.as_ref();
    match input.stage {
        CleanupStage::Preparing => waiting(texts.preparing, texts.list_first, locale),
        CleanupStage::Running => waiting(texts.cleaning_now, texts.cleaning_hint, locale),
        CleanupStage::RunFailed => words(
            Mood::Neutral,
            texts.clean_failed,
            texts.clean_failed_hint,
            button(texts.scan_again, Deed::Scan),
        ),
        CleanupStage::Done(outcome) => finished(outcome, locale),
        CleanupStage::Idle | CleanupStage::Asking(_) => resting(scan, input.ticks, sum, locale),
        CleanupStage::PreviewFailed => DisksVerdict {
            alert: Some(texts.preview_failed),
            ..resting(scan, input.ticks, sum, locale)
        },
    }
}

fn button(label: &'static str, deed: Deed) -> VerdictButton {
    VerdictButton {
        label,
        deed,
        is_busy: false,
    }
}

fn words(
    mood: Mood,
    headline: impl Into<String>,
    sentence: impl Into<String>,
    button: VerdictButton,
) -> DisksVerdict {
    DisksVerdict {
        mood,
        headline: headline.into(),
        warning: None,
        sentence: sentence.into(),
        counter: None,
        report: Vec::new(),
        alert: None,
        button: Some(button),
        panel: None,
    }
}

fn scanning(input: &VerdictInput<'_>, locale: Locale) -> DisksVerdict {
    let texts = &locale.texts().disks;
    let label = if input.overview.scan.is_some() {
        texts.scan_again
    } else {
        texts.scan_start
    };
    let pressed = VerdictButton {
        is_busy: true,
        ..button(label, Deed::Scan)
    };
    DisksVerdict {
        counter: input
            .status
            .filter(|status| status.is_running)
            .map(|status| {
                (texts.scan_running)(
                    &format::count(status.files, locale),
                    &format::bytes(status.bytes, locale),
                )
            }),
        ..words(Mood::Neutral, texts.scanning, texts.scanning_hint, pressed)
    }
}

/// The list is being made or the files are going: the button cannot be pressed again.
fn waiting(headline: &str, sentence: &str, locale: Locale) -> DisksVerdict {
    let pressed = VerdictButton {
        is_busy: true,
        ..button(locale.texts().disks.clean_now, Deed::Clean)
    };
    words(Mood::Neutral, headline, sentence, pressed)
}

fn finished(outcome: &Outcome, locale: Locale) -> DisksVerdict {
    let texts = &locale.texts().disks;
    let (mood, headline) = if outcome.freed > 0 {
        let size = format::bytes(outcome.freed, locale);
        (Mood::Calm, (texts.freed)(&size))
    } else {
        (Mood::Neutral, texts.nothing_deleted.to_owned())
    };
    DisksVerdict {
        report: outcome.lines.clone(),
        ..words(mood, headline, "", button(texts.scan_again, Deed::Scan))
    }
}

/// Nothing is under way: what the scan and the ticks say.
fn resting(scan: Option<&ScanResult>, ticks: &Ticks, sum: &Sum, locale: Locale) -> DisksVerdict {
    let texts = &locale.texts().disks;
    let Some(scan) = scan else {
        return words(
            Mood::Neutral,
            texts.scan_first,
            texts.scan_first_hint,
            button(texts.scan_start, Deed::Scan),
        );
    };
    if sum.count > 0 {
        return ticked(sum, locale);
    }
    // a safe item that can be ticked and is not: the user took the tick off
    let is_unticked = scan.candidates.iter().any(|candidate| {
        is_safe_default(candidate) && !ticks.is_ticked(scan.finished_at, candidate)
    });
    // with nothing ticked, a safe item of unread size may still hold something
    let is_unread = scan
        .candidates
        .iter()
        .any(|candidate| candidate.group == Group::Safe && is_size_unread(candidate));
    if is_unticked || is_unread {
        let pressed = if is_unticked {
            button(texts.tick_safe, Deed::TickSafe)
        } else {
            button(texts.scan_again, Deed::Scan)
        };
        return words(
            Mood::Neutral,
            texts.none_ticked,
            texts.none_ticked_hint,
            pressed,
        );
    }
    let has_to_check = scan
        .candidates
        .iter()
        .any(|candidate| candidate.group != Group::Safe && is_shown(candidate));
    let sentence = if has_to_check {
        format!("{} {}", texts.nothing_to_clean_hint, texts.check_below)
    } else {
        texts.nothing_to_clean_hint.to_owned()
    };
    words(
        Mood::Calm,
        texts.nothing_to_clean,
        sentence,
        button(texts.scan_again, Deed::Scan),
    )
}

fn ticked(sum: &Sum, locale: Locale) -> DisksVerdict {
    let texts = &locale.texts().disks;
    // only an item that needs admin can be ticked with no size read yet
    let headline = if sum.bytes == 0 {
        texts.size_later.to_owned()
    } else {
        (texts.can_free)(&format::bytes(sum.bytes, locale), sum.is_upper_bound)
    };
    let sentence = if sum.has_own_files {
        texts.list_first.to_owned()
    } else {
        format!("{} {}", texts.caches_only, texts.list_first)
    };
    DisksVerdict {
        warning: sum.has_own_files.then_some(texts.own_files),
        ..words(
            Mood::Alarm,
            headline,
            sentence,
            button(texts.clean_now, Deed::Clean),
        )
    }
}

fn panel_of(volumes: &[Volume], sum: &Sum, locale: Locale) -> Option<Panel> {
    let volume = volumes
        .iter()
        .find(|volume| volume.letter == SYSTEM_DRIVE)?;
    let texts = &locale.texts().disks;
    let used = volume_row(volume, locale).used_percent;
    let green = freed_squares(sum.on_system, volume.total_bytes).min(used);
    let after = (sum.on_system > 0).then(|| {
        let free = volume.free_bytes.saturating_add(sum.on_system);
        Reading {
            label: texts.after_cleanup,
            up_to: sum.system_is_upper_bound.then_some(texts.up_to_word),
            figure: format::size_figure(free.min(volume.total_bytes), locale),
        }
    });
    Some(Panel {
        label: (texts.drive_full)(used),
        caption: if green > 0 {
            texts.squares_freed
        } else {
            texts.squares_used
        },
        lit: used - green,
        green,
        empty: 100 - used,
        paths: SquarePaths {
            used: squares_path(0, used - green),
            freed: squares_path(used - green, green),
            free: squares_path(used, 100 - used),
        },
        now: Reading {
            label: texts.free_on_c,
            up_to: None,
            figure: format::size_figure(volume.free_bytes, locale),
        },
        after,
    })
}

/// The squares from `from` on as one path, 25 in a row: a square of 10 with corners of 2, 2 apart from the next one.
fn squares_path(from: u8, count: u8) -> String {
    (from..from.saturating_add(count)).fold(String::new(), |mut path, index| {
        // writing into a String cannot fail
        let _ = write!(
            path,
            "M{} {}h6a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2h-6a2 2 0 0 1-2-2v-6a2 2 0 0 1 2-2z",
            u32::from(index % 25) * 12 + 2,
            u32::from(index / 25) * 12,
        );
        path
    })
}

/// The percent of the drive the bytes are, rounded; anything above zero takes at least one square.
fn freed_squares(bytes: u64, total: u64) -> u8 {
    if bytes == 0 {
        return 0;
    }
    let percent = bytes
        .saturating_mul(100)
        .saturating_add(total / 2)
        .checked_div(total)
        .unwrap_or(0);
    u8::try_from(percent.clamp(1, 100)).unwrap_or(100)
}

#[cfg(test)]
mod tests {
    use vitals_ipc::{Candidate, CandidateKind, Group, Volume};

    use super::*;
    use crate::format;
    use crate::texts::DisksPage;
    use crate::views::disks::cleanup::{Outcome, Question};
    use crate::views::disks::ticks::tests::{GIB, SCAN, a, b, c, d, e, f, g, items, scan};

    fn texts() -> &'static DisksPage {
        &Locale::En.texts().disks
    }

    /// The page as the cases see it: drive C of 500 GiB with 100 free, scanned, nothing running
    struct Page {
        overview: DisksOverview,
        status: Option<ScanStatus>,
        ticks: Ticks,
        stage: CleanupStage,
        is_starting: bool,
    }

    impl Page {
        fn new(candidates: Vec<Candidate>) -> Self {
            Self {
                overview: DisksOverview {
                    volumes: vec![volume("C", 100)],
                    physical_disks: vec![],
                    scan: Some(scan(SCAN, candidates)),
                },
                status: None,
                ticks: Ticks::default(),
                stage: CleanupStage::Idle,
                is_starting: false,
            }
        }

        fn tick(mut self, candidates: &[Candidate], is_ticked: bool) -> Self {
            for candidate in candidates {
                self.ticks.set(SCAN, &candidate.id, is_ticked);
            }
            self
        }

        fn at(mut self, stage: CleanupStage) -> Self {
            self.stage = stage;
            self
        }

        fn read(&self, locale: Locale) -> DisksVerdict {
            verdict_of(
                &VerdictInput {
                    overview: &self.overview,
                    status: self.status.as_ref(),
                    ticks: &self.ticks,
                    stage: &self.stage,
                    is_starting: self.is_starting,
                },
                locale,
            )
        }

        fn verdict(&self) -> DisksVerdict {
            self.read(Locale::En)
        }
    }

    fn volume(letter: &str, free_gib: u64) -> Volume {
        Volume {
            letter: letter.to_owned(),
            label: String::new(),
            total_bytes: 500 * GIB,
            free_bytes: free_gib * GIB,
        }
    }

    fn button(label: &'static str, deed: Deed) -> VerdictButton {
        VerdictButton {
            label,
            deed,
            is_busy: false,
        }
    }

    fn figure(digits: &str) -> Figure {
        Figure {
            digits: digits.to_owned(),
            unit: "GB",
        }
    }

    fn after(up_to: bool, digits: &str) -> Reading {
        Reading {
            label: texts().after_cleanup,
            up_to: up_to.then_some(texts().up_to_word),
            figure: figure(digits),
        }
    }

    fn squares(panel: &Panel) -> (u8, u8, u8) {
        (panel.lit, panel.green, panel.empty)
    }

    fn caches_sentence() -> String {
        format!("{} {}", texts().caches_only, texts().list_first)
    }

    fn done(freed: u64) -> CleanupStage {
        CleanupStage::Done(Outcome {
            freed,
            lines: vec!["the report".to_owned()],
        })
    }

    fn running_scan() -> ScanStatus {
        ScanStatus {
            is_running: true,
            files: 1200,
            bytes: 2 * GIB,
        }
    }

    #[test]
    fn v1_the_safe_ticks_say_what_can_be_freed() {
        assert_eq!(
            Page::new(items()).verdict(),
            DisksVerdict {
                mood: Mood::Alarm,
                headline: "Up to 10.0 GB can be freed".to_owned(),
                warning: None,
                sentence: caches_sentence(),
                counter: None,
                report: vec![],
                alert: None,
                button: Some(button(texts().clean_now, Deed::Clean)),
                panel: Some(Panel {
                    label: "Drive C is 80 % full".to_owned(),
                    caption: texts().squares_freed,
                    lit: 78,
                    green: 2,
                    empty: 20,
                    paths: SquarePaths {
                        used: squares_path(0, 78),
                        freed: squares_path(78, 2),
                        free: squares_path(80, 20),
                    },
                    now: Reading {
                        label: texts().free_on_c,
                        up_to: None,
                        figure: figure("100.0"),
                    },
                    after: Some(after(true, "108.0")),
                }),
            }
        );
        let ru = Page::new(items()).read(Locale::Ru);
        let size = format::bytes(10 * GIB, Locale::Ru);
        assert_eq!(
            ru.headline,
            (Locale::Ru.texts().disks.can_free)(&size, true)
        );
    }

    #[test]
    fn v2_ticked_files_of_the_user_are_warned_about() {
        let verdict = Page::new(items()).tick(&[f()], true).verdict();
        assert_eq!(verdict.headline, "Up to 14.0 GB can be freed");
        assert_eq!(verdict.warning, Some(texts().own_files));
        assert_eq!(verdict.sentence, texts().list_first);
        let panel = verdict.panel.unwrap();
        assert_eq!(panel.after, Some(after(true, "112.0")));
        assert_eq!(panel.green, 2);
    }

    #[test]
    fn v3_a_sum_without_a_bound_has_no_up_to() {
        let verdict = Page::new(vec![a()]).verdict();
        assert_eq!(verdict.headline, "3.0 GB can be freed");
        let panel = verdict.panel.unwrap();
        assert_eq!(panel.after, Some(after(false, "103.0")));
        assert_eq!(squares(&panel), (79, 1, 20));
    }

    #[test]
    fn v4_ticks_on_another_drive_change_nothing_on_the_panel() {
        let verdict = Page::new(vec![c()]).verdict();
        assert_eq!(verdict.headline, "2.0 GB can be freed");
        assert_eq!(verdict.button, Some(button(texts().clean_now, Deed::Clean)));
        let panel = verdict.panel.unwrap();
        assert_eq!(panel.after, None);
        assert_eq!(squares(&panel), (80, 0, 20));
        assert_eq!(panel.caption, texts().squares_used);
    }

    #[test]
    fn v5_with_nothing_ticked_the_button_ticks_the_safe_ones() {
        let verdict = Page::new(items()).tick(&[a(), b(), c()], false).verdict();
        assert_eq!(verdict.mood, Mood::Neutral);
        assert_eq!(verdict.headline, texts().none_ticked);
        assert_eq!(verdict.warning, None);
        assert_eq!(verdict.sentence, texts().none_ticked_hint);
        assert_eq!(
            verdict.button,
            Some(button(texts().tick_safe, Deed::TickSafe))
        );
        assert_eq!(verdict.panel.unwrap().after, None);
    }

    #[test]
    fn v6_an_item_without_a_path_is_a_bound_on_the_system_drive() {
        let pathless = Candidate::new(Group::Safe, CandidateKind::DockerDangling, None, GIB);
        let verdict = Page::new(vec![pathless]).verdict();
        assert_eq!(verdict.headline, "Up to 1.0 GB can be freed");
        assert_eq!(verdict.panel.unwrap().after, Some(after(true, "101.0")));
    }

    #[test]
    fn v7_a_ticked_item_of_unknown_size_gives_a_headline_without_one() {
        let verdict = Page::new(vec![e()]).tick(&[e()], true).verdict();
        assert_eq!(verdict.mood, Mood::Alarm);
        assert_eq!(verdict.headline, texts().size_later);
        assert_eq!(verdict.button, Some(button(texts().clean_now, Deed::Clean)));
        let panel = verdict.panel.unwrap();
        assert_eq!(panel.after, None);
        assert_eq!(panel.green, 0);
    }

    #[test]
    fn v8_nothing_to_clean_is_calm_and_names_the_list_to_check() {
        for candidates in [vec![], vec![d()]] {
            let verdict = Page::new(candidates).verdict();
            assert_eq!(verdict.mood, Mood::Calm);
            assert_eq!(verdict.headline, texts().nothing_to_clean);
            assert_eq!(verdict.sentence, texts().nothing_to_clean_hint);
            assert_eq!(verdict.button, Some(button(texts().scan_again, Deed::Scan)));
        }
        let verdict = Page::new(vec![f(), g()]).verdict();
        assert_eq!(verdict.mood, Mood::Calm);
        assert_eq!(verdict.headline, texts().nothing_to_clean);
        assert_eq!(
            verdict.sentence,
            format!("{} {}", texts().nothing_to_clean_hint, texts().check_below)
        );
    }

    #[test]
    fn v9_without_a_scan_the_page_asks_for_one() {
        let mut page = Page::new(vec![]);
        page.overview.scan = None;
        let verdict = page.verdict();
        assert_eq!(verdict.mood, Mood::Neutral);
        assert_eq!(verdict.headline, texts().scan_first);
        assert_eq!(verdict.sentence, texts().scan_first_hint);
        assert_eq!(verdict.button, Some(button(texts().scan_start, Deed::Scan)));
        let panel = verdict.panel.unwrap();
        assert_eq!(panel.after, None);
        assert_eq!(squares(&panel), (80, 0, 20));
    }

    #[test]
    fn v10_a_finished_run_says_what_it_freed() {
        let verdict = Page::new(items()).at(done(3 * GIB)).verdict();
        assert_eq!(verdict.mood, Mood::Calm);
        assert_eq!(verdict.headline, "3.0 GB freed");
        assert_eq!(verdict.report, ["the report"]);
        assert_eq!(verdict.button, Some(button(texts().scan_again, Deed::Scan)));

        let verdict = Page::new(items()).at(done(0)).verdict();
        assert_eq!(verdict.mood, Mood::Neutral);
        assert_eq!(verdict.headline, texts().nothing_deleted);
        assert_eq!(verdict.report, ["the report"]);
        assert_eq!(verdict.button, Some(button(texts().scan_again, Deed::Scan)));
    }

    #[test]
    fn v11_a_running_scan_counts_apart_from_the_sentence() {
        for stage in [CleanupStage::Idle, done(GIB), CleanupStage::RunFailed] {
            let mut page = Page::new(items()).at(stage);
            page.status = Some(running_scan());
            let verdict = page.verdict();
            assert_eq!(verdict.mood, Mood::Neutral);
            assert_eq!(verdict.headline, texts().scanning);
            assert_eq!(verdict.sentence, texts().scanning_hint);
            assert_eq!(
                verdict.counter.as_deref(),
                Some("Scanning: 1,200 files, 2.0 GB")
            );
            let pressed = verdict.button.unwrap();
            assert_eq!((pressed.deed, pressed.is_busy), (Deed::Scan, true));
        }
    }

    #[test]
    fn v12_without_drive_c_the_words_stay_and_the_panel_goes() {
        let mut page = Page::new(items());
        page.overview.volumes = vec![volume("D", 100)];
        let verdict = page.verdict();
        assert_eq!(verdict.headline, "Up to 10.0 GB can be freed");
        assert_eq!(verdict.button, Some(button(texts().clean_now, Deed::Clean)));
        assert_eq!(verdict.panel, None);
    }

    #[test]
    fn v13_no_drive_gets_more_free_than_its_size() {
        let mut page = Page::new(vec![a(), b()]);
        page.overview.volumes = vec![volume("C", 495)];
        let panel = page.verdict().panel.unwrap();
        assert_eq!(panel.after, Some(after(true, "500.0")));
        assert_eq!(
            u32::from(panel.lit) + u32::from(panel.green) + u32::from(panel.empty),
            100
        );
    }

    #[test]
    fn an_unticked_item_of_unread_size_is_not_nothing_to_clean() {
        let verdict = Page::new(vec![e()]).verdict();
        assert_eq!(verdict.mood, Mood::Neutral);
        assert_eq!(verdict.headline, texts().none_ticked);
        assert_eq!(verdict.sentence, texts().none_ticked_hint);
        assert_eq!(verdict.button, Some(button(texts().scan_again, Deed::Scan)));
    }

    #[test]
    fn what_is_over_or_under_way_promises_nothing_for_the_ticks() {
        let mut scanning = Page::new(items());
        scanning.status = Some(running_scan());
        let finished = Page::new(items()).at(done(GIB));
        let failed = Page::new(items()).at(CleanupStage::RunFailed);
        for page in [scanning, finished, failed] {
            assert_eq!(page.ticks.ids(page.overview.scan.as_ref()).len(), 3);
            let panel = page.verdict().panel.unwrap();
            assert_eq!(panel.after, None);
            assert_eq!(squares(&panel), (80, 0, 20));
            assert_eq!(panel.paths.freed, "");
        }
    }

    #[test]
    fn the_squares_stand_25_in_a_row() {
        let square = "h6a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2h-6a2 2 0 0 1-2-2v-6a2 2 0 0 1 2-2z";
        assert_eq!(squares_path(0, 0), "");
        let row = squares_path(0, 25);
        assert_eq!(row.matches('M').count(), 25);
        assert!(row.starts_with(&format!("M2 0{square}M14 0h")));
        assert!(row.ends_with(&format!("M290 0{square}")));
        let all = squares_path(0, 100);
        assert_eq!(all.matches('M').count(), 100);
        assert!(all.starts_with(&row));
        assert!(all.ends_with(&format!("M290 36{square}")));
    }

    #[test]
    fn a_scan_that_was_asked_for_keeps_the_button_busy() {
        let mut page = Page::new(items());
        page.is_starting = true;
        let pressed = page.verdict().button.unwrap();
        assert_eq!((pressed.deed, pressed.is_busy), (Deed::Scan, true));
    }

    #[test]
    fn nothing_can_be_pressed_twice_while_the_list_is_made_or_the_files_go() {
        let preparing = Page::new(items()).at(CleanupStage::Preparing).verdict();
        assert_eq!(preparing.headline, texts().preparing);
        assert!(preparing.button.is_none_or(|pressed| pressed.is_busy));

        let cleaning = Page::new(items()).at(CleanupStage::Running).verdict();
        assert_eq!(cleaning.headline, texts().cleaning_now);
        assert_eq!(cleaning.sentence, texts().cleaning_hint);
        assert!(cleaning.button.is_none_or(|pressed| pressed.is_busy));
    }

    #[test]
    fn a_run_that_did_not_finish_asks_for_a_new_scan() {
        let mut never = Page::new(items()).at(CleanupStage::RunFailed);
        never.overview.scan = None;
        for page in [Page::new(items()).at(CleanupStage::RunFailed), never] {
            let verdict = page.verdict();
            assert_eq!(verdict.headline, texts().clean_failed);
            assert_eq!(verdict.sentence, texts().clean_failed_hint);
            assert_eq!(verdict.button, Some(button(texts().scan_again, Deed::Scan)));
        }
    }

    #[test]
    fn a_failed_preview_and_an_open_question_keep_the_ticked_verdict() {
        let idle = Page::new(items()).verdict();
        let failed = Page::new(items()).at(CleanupStage::PreviewFailed).verdict();
        assert_eq!(
            failed,
            DisksVerdict {
                alert: Some(texts().preview_failed),
                ..idle.clone()
            }
        );
        let asking = Page::new(items())
            .at(CleanupStage::Asking(Question::default()))
            .verdict();
        assert_eq!(asking, idle);
        assert_eq!(idle.button, Some(button(texts().clean_now, Deed::Clean)));
    }
}
