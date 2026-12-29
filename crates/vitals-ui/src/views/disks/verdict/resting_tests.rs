//! The verdict while nothing is under way: the sum of the ticks, the panel, nothing ticked and nothing to clean. The
//! page the cases of this module and of the stages judge is built here.

use vitals_ipc::{Candidate, CandidateKind, Group, ScanStatus, Volume};

use super::*;
use crate::format;
use crate::texts::DisksPage;
use crate::views::disks::cleanup::Outcome;
use crate::views::disks::ticks::tests::{GIB, SCAN, a, b, c, d, e, f, g, items, scan};

pub(super) fn texts() -> &'static DisksPage {
    &Locale::En.texts().disks
}

/// The page as the cases see it: drive C of 500 GiB with 100 free, scanned, nothing running
pub(super) struct Page {
    pub(super) overview: DisksOverview,
    pub(super) watch: ScanWatch,
    pub(super) ticks: Ticks,
    pub(super) stage: CleanupStage,
}

impl Page {
    pub(super) fn new(candidates: Vec<Candidate>) -> Self {
        Self {
            overview: DisksOverview {
                volumes: vec![volume("C", 100)],
                physical_disks: vec![],
                scan: Some(scan(SCAN, candidates)),
            },
            watch: ScanWatch::default(),
            ticks: Ticks::default(),
            stage: CleanupStage::Idle,
        }
    }

    pub(super) fn tick(mut self, candidates: &[Candidate], is_ticked: bool) -> Self {
        for candidate in candidates {
            self.ticks.set(SCAN, &candidate.id, is_ticked);
        }
        self
    }

    pub(super) fn at(mut self, stage: CleanupStage) -> Self {
        self.stage = stage;
        self
    }

    pub(super) fn read(&self, locale: Locale) -> DisksVerdict {
        verdict_of(
            &VerdictInput {
                overview: &self.overview,
                scan: self.watch,
                ticks: &self.ticks,
                stage: &self.stage,
            },
            locale,
        )
    }

    pub(super) fn verdict(&self) -> DisksVerdict {
        self.read(Locale::En)
    }
}

pub(super) fn volume(letter: &str, free_gib: u64) -> Volume {
    Volume {
        letter: letter.to_owned(),
        label: String::new(),
        total_bytes: 500 * GIB,
        free_bytes: free_gib * GIB,
    }
}

pub(super) fn button(label: &'static str, deed: Deed) -> VerdictButton {
    VerdictButton {
        label,
        deed,
        is_busy: false,
    }
}

pub(super) fn figure(digits: &str) -> Figure {
    Figure {
        digits: digits.to_owned(),
        unit: "GB",
    }
}

pub(super) fn after(up_to: bool, digits: &str) -> Reading {
    Reading {
        label: texts().after_cleanup,
        up_to: up_to.then_some(texts().up_to_word),
        figure: figure(digits),
    }
}

pub(super) fn squares(panel: &Panel) -> (u8, u8, u8) {
    (panel.lit, panel.green, panel.empty)
}

pub(super) fn caches_sentence() -> String {
    format!("{} {}", texts().caches_only, texts().list_first)
}

pub(super) fn done(freed: u64) -> CleanupStage {
    CleanupStage::Done(Outcome {
        freed,
        lines: vec!["the report".to_owned()],
    })
}

pub(super) fn running_scan() -> ScanStatus {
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
