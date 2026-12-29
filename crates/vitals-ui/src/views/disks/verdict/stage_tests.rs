//! The verdict while something is under way or just over: a scan, a preview, the dialog, a run.

use super::resting_tests::{Page, after, button, done, running_scan, squares, texts, volume};
use super::*;
use crate::views::disks::cleanup::Question;
use crate::views::disks::ticks::tests::{GIB, a, b, e, items};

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
        assert!(!page.watch.told(Some(running_scan())));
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
    assert!(!scanning.watch.told(Some(running_scan())));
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
    page.watch.ask();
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
