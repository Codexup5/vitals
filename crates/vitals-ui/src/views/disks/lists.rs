//! The cleanup candidates as lists: the sum of a group and the recommendation rows.

use vitals_ipc::{Candidate, Group};

use crate::format;
use crate::i18n::Locale;

/// Below a megabyte a row is noise: an empty `.turbo` of every package of a monorepo
const WORTH_SHOWING: u64 = 1024 * 1024;

/// A list has a row for it: it holds enough, or its size is unknown until admin rights are given.
pub(super) fn is_shown(candidate: &Candidate) -> bool {
    candidate.bytes >= WORTH_SHOWING || candidate.needs_admin
}

pub fn sum_of(candidates: &[Candidate], group: Group) -> u64 {
    candidates
        .iter()
        .filter(|candidate| candidate.group == group)
        .map(|candidate| candidate.bytes)
        .sum()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecommendationRow {
    pub id: String,
    pub title: &'static str,
    pub hint: &'static str,
    pub path: Option<String>,
    pub size: String,
    pub notes: Vec<String>,
    /// A disk image is compacted by hand: it gets no checkbox
    pub is_selectable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecommendationGroup {
    pub group: Group,
    pub title: &'static str,
    pub hint: &'static str,
    pub total: String,
    pub rows: Vec<RecommendationRow>,
}

fn recommendation_row(candidate: &Candidate, locale: Locale) -> RecommendationRow {
    let texts = &locale.texts().disks;
    let (title, hint) = locale.texts().disk.candidate(candidate.kind);
    let size = format::bytes(candidate.bytes, locale);
    let notes = candidate
        .last_modified
        .and_then(format::local_time)
        .map(|time| (texts.changed)(&format::date(time.date(), locale)))
        .into_iter()
        .collect();
    RecommendationRow {
        is_selectable: candidate.kind != vitals_ipc::CandidateKind::Vhdx,
        id: candidate.id.clone(),
        title,
        hint,
        path: candidate
            .path
            .as_ref()
            .map(|path| path.display().to_string()),
        size: if candidate.is_upper_bound {
            (texts.up_to)(&size)
        } else {
            size
        },
        notes,
    }
}

/// Biggest first inside each group; a candidate with nothing in it is not worth a row.
pub fn recommendation_groups(candidates: &[Candidate], locale: Locale) -> Vec<RecommendationGroup> {
    let texts = &locale.texts().disks;
    [Group::Safe, Group::Review]
        .into_iter()
        .map(|group| {
            let mut chosen: Vec<&Candidate> = candidates
                .iter()
                .filter(|candidate| candidate.group == group && is_shown(candidate))
                .collect();
            chosen.sort_by_key(|candidate| std::cmp::Reverse(candidate.bytes));
            let (title, hint) = match group {
                Group::Safe => (texts.safe, texts.safe_hint),
                Group::Review => (texts.review, texts.review_hint),
            };
            RecommendationGroup {
                group,
                title,
                hint,
                total: (texts.total)(&format::bytes(sum_of(candidates, group), locale)),
                rows: chosen
                    .into_iter()
                    .map(|candidate| recommendation_row(candidate, locale))
                    .collect(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::disks::tests::candidate;

    #[test]
    fn recommendations_hide_noise_and_put_the_biggest_first() {
        let candidates = [
            candidate(r"C:\a", Group::Safe, 5 * 1024 * 1024),
            candidate(r"C:\b", Group::Safe, 50 * 1024 * 1024),
            candidate(r"C:\c", Group::Safe, 10),
        ];
        let groups = recommendation_groups(&candidates, Locale::En);
        let safe = &groups[0];
        assert_eq!(safe.rows.len(), 2);
        assert_eq!(safe.rows[0].path.as_deref(), Some(r"C:\b"));
        assert_eq!(groups[1].rows.len(), 0);
    }
}
