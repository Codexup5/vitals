//! The verdict of the Disks page as data: the words, the one button, and the panel with drive C as a hundred squares
//! before and after the cleanup of what is ticked.

use std::fmt::Write as _;

use vitals_ipc::{DisksOverview, Group, ScanResult, Volume};

use super::cleanup::{CleanupStage, Outcome};
use super::hardware::volume_row;
use super::lists::{is_shown, is_size_unread};
use super::scan::ScanWatch;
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
    pub scan: ScanWatch,
    pub ticks: &'a Ticks,
    pub stage: &'a CleanupStage,
}

pub fn verdict_of(input: &VerdictInput<'_>, locale: Locale) -> DisksVerdict {
    let sum = sum_of_ticks(input.ticks, input.overview.scan.as_ref());
    // a scan and a run that is over leave nothing to promise for the ticks
    let is_over = matches!(input.stage, CleanupStage::Done(_) | CleanupStage::RunFailed);
    let promised = if input.scan.is_scanning() || is_over {
        Sum::default()
    } else {
        sum
    };
    DisksVerdict {
        panel: panel_of(&input.overview.volumes, &promised, locale),
        ..words_of(input, &sum, locale)
    }
}

/// The verdict without its panel; the first state that holds wins.
fn words_of(input: &VerdictInput<'_>, sum: &Sum, locale: Locale) -> DisksVerdict {
    if input.scan.is_scanning() {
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
        counter: input.scan.progress().map(|status| {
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
mod resting_tests;
#[cfg(test)]
mod stage_tests;
