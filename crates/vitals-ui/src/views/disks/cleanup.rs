//! The cleanup on the disks screen: what the dialog asks before a deletion, what the run did.

use vitals_ipc::{
    Candidate, CandidateKind, CleanupHow, CleanupOutcome, CleanupPreview, CleanupReport,
    PreviewItem,
};

use crate::format;
use crate::i18n::Locale;

/// What the panel asks for, or will not do.
fn notes_of(preview: &CleanupPreview, locale: Locale) -> Vec<String> {
    let texts = &locale.texts().disks;
    let count = |how: CleanupHow| preview.items.iter().filter(|item| item.how == how).count();
    let mut notes = Vec::new();
    if preview
        .items
        .iter()
        .any(|item| item.needs_admin && item.how == CleanupHow::Files)
    {
        notes.push(texts.preview_admin.to_owned());
    }
    if count(CleanupHow::Manual) > 0 {
        notes.push(texts.preview_manual.to_owned());
    }
    let refused = count(CleanupHow::Refused);
    if refused > 0 {
        notes.push((texts.preview_refused)(refused));
    }
    notes
}

/// What the run did, and what went wrong item by item.
pub fn report_lines(report: &CleanupReport, locale: Locale) -> Vec<String> {
    let texts = &locale.texts().disks;
    let total = report.total;
    let skipped = total.busy + total.changed + total.refused;
    let mut lines = vec![(texts.report)(
        &format::count(total.deleted, locale),
        &format::count(skipped, locale),
        &format::bytes(total.freed, locale),
    )];
    if skipped > 0 {
        lines.push((texts.report_skipped)(
            &format::count(total.busy, locale),
            &format::count(total.changed, locale),
            &format::count(total.refused, locale),
        ));
    }
    for item in &report.items {
        match item.outcome {
            CleanupOutcome::Declined if item.kind == CandidateKind::WindowsTemp => {
                lines.push(texts.declined.to_owned());
            }
            CleanupOutcome::Declined | CleanupOutcome::Failed => {
                let (title, _) = locale.texts().disk.candidate(item.kind);
                lines.push((texts.failed)(title));
            }
            CleanupOutcome::Done | CleanupOutcome::Skipped => {}
        }
    }
    lines
}

/// One thing the run will delete
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionRow {
    pub title: &'static str,
    pub size: String,
    /// Only when the list holds its kind twice
    pub path: Option<String>,
}

/// What the dialog asks before a deletion: the list the core answered with
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Question {
    pub plan_id: u64,
    /// The candidates of the rows: they are unticked after the run
    pub ids: Vec<String>,
    pub rows: Vec<QuestionRow>,
    pub total: String,
    /// What the panel asks for, or will not do
    pub notes: Vec<String>,
    /// Nothing would be deleted or run: confirming only closes
    pub is_empty: bool,
}

pub fn question_of(preview: &CleanupPreview, candidates: &[Candidate], locale: Locale) -> Question {
    let texts = &locale.texts().disks;
    let going: Vec<&PreviewItem> = preview
        .items
        .iter()
        .filter(|item| matches!(item.how, CleanupHow::Files | CleanupHow::Command))
        .collect();
    let candidate_of = |item: &PreviewItem| {
        candidates
            .iter()
            .find(|candidate| candidate.id == item.candidate_id)
    };
    // a command frees only a part of what the scan saw
    let is_bound = |item: &PreviewItem| {
        item.how == CleanupHow::Command
            || candidate_of(item).is_some_and(|candidate| candidate.is_upper_bound)
    };
    let size = |bytes: u64, is_upper_bound: bool| {
        let size = format::bytes(bytes, locale);
        if is_upper_bound {
            (texts.up_to)(&size)
        } else {
            size
        }
    };
    let rows = going
        .iter()
        .map(|item| QuestionRow {
            title: locale.texts().disk.candidate(item.kind).0,
            size: size(item.bytes, is_bound(item)),
            path: candidate_of(item)
                .filter(|_| going.iter().filter(|other| other.kind == item.kind).count() > 1)
                .and_then(|candidate| candidate.path.as_ref())
                .map(|path| path.display().to_string()),
        })
        .collect();
    Question {
        plan_id: preview.plan_id,
        ids: going.iter().map(|item| item.candidate_id.clone()).collect(),
        rows,
        total: size(
            going.iter().map(|item| item.bytes).sum(),
            going.iter().any(|item| is_bound(item)),
        ),
        notes: notes_of(preview, locale),
        is_empty: going
            .iter()
            .all(|item| item.how == CleanupHow::Files && item.files == 0),
    }
}

/// What a finished run did
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    pub freed: u64,
    pub lines: Vec<String>,
}

pub fn outcome_of(report: &CleanupReport, locale: Locale) -> Outcome {
    Outcome {
        freed: report.total.freed,
        lines: report_lines(report, locale),
    }
}

/// Where the cleanup of the page is
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum CleanupStage {
    #[default]
    Idle,
    Preparing,
    Asking(Question),
    Running,
    Done(Outcome),
    PreviewFailed,
    RunFailed,
}

impl CleanupStage {
    /// The list is being made, the dialog asks or the files are going
    pub const fn is_busy(&self) -> bool {
        matches!(self, Self::Preparing | Self::Asking(_) | Self::Running)
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use vitals_ipc::{CleanupItemReport, CleanupTally, Group};

    use super::*;
    use crate::views::disks::ticks::tests::{GIB, a, b, c, e, f, g, ids_of};

    fn previewed(candidate: &Candidate, how: CleanupHow, files: u64, bytes: u64) -> PreviewItem {
        PreviewItem {
            candidate_id: candidate.id.clone(),
            kind: candidate.kind,
            how,
            files,
            bytes,
            needs_admin: candidate.needs_admin,
        }
    }

    fn asked(items: Vec<PreviewItem>, candidates: &[Candidate]) -> Question {
        question_of(
            &CleanupPreview { plan_id: 7, items },
            candidates,
            Locale::En,
        )
    }

    fn row(kind: CandidateKind, size: &str, path: Option<&str>) -> QuestionRow {
        QuestionRow {
            title: Locale::En.texts().disk.candidate(kind).0,
            size: size.to_owned(),
            path: path.map(str::to_owned),
        }
    }

    #[test]
    fn the_question_lists_what_goes_with_its_total() {
        let candidates = [a(), b(), g()];
        let question = asked(
            vec![
                previewed(&a(), CleanupHow::Files, 1200, 3 * GIB),
                previewed(&b(), CleanupHow::Command, 0, 5 * GIB),
                previewed(&g(), CleanupHow::Manual, 0, 20 * GIB),
            ],
            &candidates,
        );
        assert_eq!(
            question,
            Question {
                plan_id: 7,
                ids: ids_of(&[a(), b()]),
                rows: vec![
                    row(CandidateKind::UserTemp, "3.0 GB", None),
                    row(CandidateKind::NpmCache, "up to 5.0 GB", None),
                ],
                total: "up to 8.0 GB".to_owned(),
                notes: vec![Locale::En.texts().disks.preview_manual.to_owned()],
                is_empty: false,
            }
        );
    }

    #[test]
    fn two_items_of_one_kind_are_told_apart_by_their_paths() {
        let other = Candidate::new(
            Group::Safe,
            CandidateKind::NextCache,
            Some(PathBuf::from(r"C:\Code\site\.next\cache")),
            GIB,
        );
        let question = asked(
            vec![
                previewed(&c(), CleanupHow::Files, 20, 2 * GIB),
                previewed(&other, CleanupHow::Files, 10, GIB),
            ],
            &[c(), other.clone()],
        );
        assert_eq!(
            question.rows,
            [
                row(
                    CandidateKind::NextCache,
                    "2.0 GB",
                    Some(r"D:\Code\app\.next\cache")
                ),
                row(
                    CandidateKind::NextCache,
                    "1.0 GB",
                    Some(r"C:\Code\site\.next\cache")
                ),
            ]
        );
        assert_eq!(question.total, "3.0 GB");
        assert_eq!(question.ids, ids_of(&[c(), other]));
    }

    #[test]
    fn a_command_or_an_upper_bound_makes_the_total_a_bound() {
        let pathless = Candidate::new(Group::Safe, CandidateKind::DockerDangling, None, GIB);
        let command = asked(
            vec![previewed(&pathless, CleanupHow::Command, 0, GIB)],
            std::slice::from_ref(&pathless),
        );
        assert_eq!(command.total, "up to 1.0 GB");
        assert!(!command.is_empty);
        let bound = asked(vec![previewed(&f(), CleanupHow::Files, 9, GIB)], &[f()]);
        assert_eq!(bound.total, "up to 1.0 GB");
    }

    #[test]
    fn a_plan_with_nothing_to_delete_is_empty_and_keeps_its_notes() {
        let texts = &Locale::En.texts().disks;
        let refused = asked(vec![previewed(&a(), CleanupHow::Refused, 0, 0)], &[a()]);
        assert_eq!(refused.plan_id, 7);
        assert!(refused.is_empty);
        assert_eq!(refused.rows, Vec::<QuestionRow>::new());
        assert_eq!(refused.ids, Vec::<String>::new());
        assert_eq!(refused.notes, [(texts.preview_refused)(1)]);
        let admin = asked(vec![previewed(&e(), CleanupHow::Files, 0, 0)], &[e()]);
        assert!(admin.is_empty);
        assert_eq!(admin.notes, [texts.preview_admin]);
    }

    #[test]
    fn the_page_is_busy_from_the_preview_to_the_end_of_the_run() {
        let stages = [
            (CleanupStage::Idle, false),
            (CleanupStage::Preparing, true),
            (CleanupStage::Asking(Question::default()), true),
            (CleanupStage::Running, true),
            (CleanupStage::Done(Outcome::default()), false),
            (CleanupStage::PreviewFailed, false),
            (CleanupStage::RunFailed, false),
        ];
        for (stage, is_busy) in stages {
            assert_eq!(stage.is_busy(), is_busy, "{stage:?}");
        }
    }

    fn finished() -> CleanupReport {
        CleanupReport {
            finished_at: 0,
            items: vec![
                CleanupItemReport {
                    candidate_id: "a".to_owned(),
                    kind: CandidateKind::UserTemp,
                    outcome: CleanupOutcome::Done,
                    tally: CleanupTally {
                        deleted: 10,
                        busy: 2,
                        changed: 1,
                        refused: 0,
                        freed: 2 * 1024 * 1024,
                    },
                },
                CleanupItemReport {
                    candidate_id: "b".to_owned(),
                    kind: CandidateKind::WindowsTemp,
                    outcome: CleanupOutcome::Declined,
                    tally: CleanupTally::default(),
                },
            ],
            total: CleanupTally {
                deleted: 10,
                busy: 2,
                changed: 1,
                refused: 0,
                freed: 2 * 1024 * 1024,
            },
        }
    }

    #[test]
    fn the_outcome_is_what_was_freed_with_the_lines_of_the_report() {
        let report = finished();
        assert_eq!(
            outcome_of(&report, Locale::En),
            Outcome {
                freed: 2 * 1024 * 1024,
                lines: report_lines(&report, Locale::En),
            }
        );
    }

    #[test]
    fn the_report_counts_and_names_what_failed() {
        let report = finished();
        let lines = report_lines(&report, Locale::En);
        assert_eq!(lines[0], "Files deleted: 10 · skipped: 3 · freed: 2.0 MB");
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[2], Locale::En.texts().disks.declined);
    }
}
