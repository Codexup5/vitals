//! The cleanup candidates as lists: the two cleanup lists and the words for their ticks.

use vitals_ipc::{Candidate, CandidateKind, Group};

use crate::format;
use crate::i18n::Locale;

/// Below a megabyte a row is noise: an empty `.turbo` of every package of a monorepo
const WORTH_SHOWING: u64 = 1024 * 1024;

/// A list has a row for it: it holds enough, or its size is unknown until admin rights are given.
pub(super) fn is_shown(candidate: &Candidate) -> bool {
    candidate.bytes >= WORTH_SHOWING || candidate.needs_admin
}

/// Only admin rights can read its size, and they were not given yet.
pub(super) fn is_size_unread(candidate: &Candidate) -> bool {
    candidate.needs_admin && candidate.bytes == 0
}

/// The size is a bound: the core says so, or there is no path. Docker prunes inside its disk image, and Windows may get
/// the space back only after compacting.
pub(super) fn is_bound(candidate: &Candidate) -> bool {
    candidate.is_upper_bound || candidate.path.is_none()
}

/// The size in words, with "up to" before a bound
pub(super) fn size_label(bytes: u64, is_upper_bound: bool, locale: Locale) -> String {
    let size = format::bytes(bytes, locale);
    if is_upper_bound {
        (locale.texts().disks.up_to)(&size)
    } else {
        size
    }
}

/// The rows of a group, biggest first
fn shown_of(candidates: &[Candidate], group: Group) -> Vec<&Candidate> {
    let mut shown: Vec<&Candidate> = candidates
        .iter()
        .filter(|candidate| candidate.group == group && is_shown(candidate))
        .collect();
    shown.sort_by_key(|candidate| std::cmp::Reverse(candidate.bytes));
    shown
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanupRow {
    pub id: String,
    pub title: &'static str,
    /// "Up to" stands before an upper bound; an unread item that needs admin rights has no figure
    pub size: String,
    pub note: &'static str,
    pub path: Option<String>,
    /// The path under the title: the list has another item of this kind
    pub second_line: Option<String>,
    /// A disk image is compacted by hand: it gets no checkbox
    pub can_tick: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewList {
    pub rows: Vec<CleanupRow>,
    /// What the rows add up to; "up to" stands before it when one of them is a bound or has no path
    pub sum: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanupLists {
    pub safe: Vec<CleanupRow>,
    pub review: ReviewList,
}

impl CleanupLists {
    /// Neither list has a row
    pub fn is_empty(&self) -> bool {
        self.safe.is_empty() && self.review.rows.is_empty()
    }
}

fn cleanup_row(candidate: &Candidate, is_twice: bool, locale: Locale) -> CleanupRow {
    let texts = &locale.texts().disks;
    let (title, note) = locale.texts().disk.candidate(candidate.kind);
    let path = candidate
        .path
        .as_ref()
        .map(|path| path.display().to_string());
    CleanupRow {
        id: candidate.id.clone(),
        title,
        size: if is_size_unread(candidate) {
            texts.size_unknown.to_owned()
        } else {
            size_label(candidate.bytes, is_bound(candidate), locale)
        },
        note,
        second_line: path.clone().filter(|_| is_twice),
        path,
        can_tick: candidate.kind != CandidateKind::Vhdx,
    }
}

fn cleanup_rows(shown: &[&Candidate], locale: Locale) -> Vec<CleanupRow> {
    shown
        .iter()
        .map(|candidate| {
            let same_kind = shown.iter().filter(|other| other.kind == candidate.kind);
            cleanup_row(candidate, same_kind.count() > 1, locale)
        })
        .collect()
}

/// The safe items and the ones to check, biggest first; an item too small to be worth a row is in neither.
pub fn cleanup_lists(candidates: &[Candidate], locale: Locale) -> CleanupLists {
    let review = shown_of(candidates, Group::Review);
    let sum = size_label(
        review.iter().map(|candidate| candidate.bytes).sum(),
        review.iter().any(|candidate| is_bound(candidate)),
        locale,
    );
    CleanupLists {
        safe: cleanup_rows(&shown_of(candidates, Group::Safe), locale),
        review: ReviewList {
            rows: cleanup_rows(&review, locale),
            sum,
        },
    }
}

/// How many of the rows of the safe list are among the ticked ids
pub fn ticked_count(safe_ids: &[String], ticked: &[String]) -> usize {
    safe_ids.iter().filter(|id| ticked.contains(id)).count()
}

/// How many items of the safe list are ticked, in words
pub fn ticked_label(ticked: usize, of: usize, locale: Locale) -> String {
    let texts = &locale.texts().disks;
    if ticked == of {
        texts.all_ticked.to_owned()
    } else {
        (texts.ticked_of)(ticked, of)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::disks::tests::candidate;
    use crate::views::disks::ticks::tests::{GIB, a, b, c, d, e, f, g, items};

    fn ids(rows: &[CleanupRow]) -> Vec<String> {
        rows.iter().map(|row| row.id.clone()).collect()
    }

    #[test]
    fn the_lists_put_the_biggest_first_and_leave_out_noise() {
        let lists = cleanup_lists(&items(), Locale::En);
        assert_eq!(ids(&lists.safe), [b().id, a().id, c().id, e().id]);
        assert_eq!(ids(&lists.review.rows), [g().id, f().id]);
    }

    #[test]
    fn a_row_says_its_size_its_note_and_its_path() {
        let lists = cleanup_lists(&items(), Locale::En);
        let sizes: Vec<&str> = lists.safe.iter().map(|row| row.size.as_str()).collect();
        assert_eq!(sizes, ["up to 5.0 GB", "3.0 GB", "2.0 GB", "unknown"]);
        let (title, note) = Locale::En.texts().disk.candidate(CandidateKind::NpmCache);
        assert_eq!(
            lists.safe[0],
            CleanupRow {
                id: b().id,
                title,
                size: "up to 5.0 GB".to_owned(),
                note,
                path: Some(r"C:\Users\me\AppData\Local\npm-cache".to_owned()),
                second_line: None,
                can_tick: true,
            }
        );
    }

    #[test]
    fn a_row_without_a_path_is_a_bound() {
        let pathless = Candidate::new(Group::Safe, CandidateKind::DockerDangling, None, GIB);
        let lists = cleanup_lists(&[pathless], Locale::En);
        assert_eq!(lists.safe[0].size, "up to 1.0 GB");
    }

    #[test]
    fn the_review_list_has_its_sum_and_no_tick_on_a_disk_image() {
        let review = cleanup_lists(&items(), Locale::En).review;
        assert_eq!(review.sum, "up to 24.0 GB");
        let ticks: Vec<bool> = review.rows.iter().map(|row| row.can_tick).collect();
        assert_eq!(ticks, [false, true]);
    }

    #[test]
    fn a_review_sum_is_a_bound_only_when_an_item_is_one() {
        let exact = candidate(r"C:\a", Group::Review, 2 * GIB);
        let review = cleanup_lists(std::slice::from_ref(&exact), Locale::En).review;
        assert_eq!(review.sum, "2.0 GB");
        let pathless = Candidate::new(Group::Review, CandidateKind::DockerDangling, None, GIB);
        let review = cleanup_lists(&[exact, pathless], Locale::En).review;
        assert_eq!(review.sum, "up to 3.0 GB");
    }

    #[test]
    fn two_items_of_one_kind_show_their_paths() {
        let other = Candidate::new(
            Group::Safe,
            CandidateKind::NextCache,
            Some(r"E:\site\.next\cache".into()),
            GIB,
        );
        let lists = cleanup_lists(&[a(), c(), other], Locale::En);
        let lines: Vec<Option<&str>> = lists
            .safe
            .iter()
            .map(|row| row.second_line.as_deref())
            .collect();
        assert_eq!(
            lines,
            [
                None,
                Some(r"D:\Code\app\.next\cache"),
                Some(r"E:\site\.next\cache")
            ]
        );
    }

    #[test]
    fn the_lists_are_empty_only_without_a_row_in_either() {
        assert!(cleanup_lists(&[], Locale::En).is_empty());
        assert!(cleanup_lists(&[d()], Locale::En).is_empty());
        assert!(!cleanup_lists(&[a()], Locale::En).is_empty());
        assert!(!cleanup_lists(&[f()], Locale::En).is_empty());
    }

    #[test]
    fn only_the_ticked_rows_of_the_safe_list_are_counted() {
        let safe = [a().id, b().id, c().id];
        assert_eq!(ticked_count(&safe, &[]), 0);
        assert_eq!(ticked_count(&safe, &[c().id, a().id, f().id]), 2);
    }

    #[test]
    fn the_label_counts_the_ticks_until_all_are_on() {
        assert_eq!(ticked_label(3, 4, Locale::En), "3 of 4 ticked");
        assert_eq!(ticked_label(4, 4, Locale::En), "all ticked");
        assert_eq!(ticked_label(3, 4, Locale::Ru), "отмечено 3 из 4");
        assert_eq!(ticked_label(4, 4, Locale::Ru), "всё отмечено");
    }
}
