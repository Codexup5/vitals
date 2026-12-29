//! What the disks screen shows: the counters, the volumes, the drives, the treemap of the home and the cleanup
//! preview, computed from the answers of the core.

use vitals_ipc::{DisksOverview, Group, ScanStatus};

use crate::format;
use crate::i18n::Locale;
use crate::ipc::IpcError;

pub mod cleanup;
pub mod hardware;
pub mod lists;
pub mod map;
pub mod squarify;
pub mod ticks;
pub mod treemap;
pub mod verdict;

pub use hardware::{DriveRow, RING_CIRCUMFERENCE, RING_RADIUS, Ring, VolumeRow, ring_of};
use hardware::{drive_row, volume_row};
pub use lists::{RecommendationGroup, RecommendationRow, recommendation_groups, sum_of};
pub use squarify::{Rect, squarify};
pub use treemap::{
    LegendEntry, TREEMAP_HEIGHT, TREEMAP_WIDTH, TileFill, Treemap, TreemapMode, TreemapTile,
    cleanup_status, treemap,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kpi {
    pub key: &'static str,
    pub label: String,
    pub value: String,
    pub hint: Option<&'static str>,
}

/// The tone of the health tag: the word always comes with it, the tone only repeats it
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Accent,
    Ok,
    Warn,
    Danger,
}

impl Tone {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Accent => "accent",
            Self::Ok => "ok",
            Self::Warn => "warn",
            Self::Danger => "danger",
        }
    }
}

/// The last answer the page has, and what became of the read after it
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Shown {
    pub overview: Option<DisksOverview>,
    pub error: Option<IpcError>,
}

impl Shown {
    /// An answer replaces the overview; a failed read keeps the last one under its error.
    pub fn take(&mut self, answer: Result<DisksOverview, IpcError>) {
        match answer {
            Ok(overview) => {
                self.overview = Some(overview);
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum DisksView {
    Loading,
    Error(&'static str),
    /// No volume and no drive answered: nothing to draw
    Empty,
    Ready {
        kpis: Vec<Kpi>,
        volumes: Vec<VolumeRow>,
        drives: Vec<DriveRow>,
        scan_label: String,
        has_scan: bool,
        recommendations: Vec<RecommendationGroup>,
    },
}

pub fn scan_label(
    overview: Option<&DisksOverview>,
    status: Option<&ScanStatus>,
    locale: Locale,
) -> String {
    let texts = &locale.texts().disks;
    if let Some(status) = status.filter(|status| status.is_running) {
        return (texts.scan_running)(
            &format::count(status.files, locale),
            &format::bytes(status.bytes, locale),
        );
    }
    let Some(scan) = overview.and_then(|overview| overview.scan.as_ref()) else {
        return texts.scan_never.to_owned();
    };
    let finished = format::local_time(scan.finished_at).map_or_else(
        || locale.texts().common.missing.to_owned(),
        |time| format::date_time(time, locale),
    );
    let last = (texts.scan_last)(&finished);
    if scan.links > 0 {
        format!(
            "{last} · {}",
            (texts.scan_links)(&format::count(scan.links, locale))
        )
    } else {
        last
    }
}

pub fn disks_view(
    answer: Option<&Result<DisksOverview, IpcError>>,
    status: Option<&ScanStatus>,
    system_drive: &str,
    locale: Locale,
) -> DisksView {
    let overview = match answer {
        None => return DisksView::Loading,
        Some(Err(error)) => return DisksView::Error(error.text(locale)),
        Some(Ok(overview)) => overview,
    };
    if overview.volumes.is_empty() && overview.physical_disks.is_empty() {
        return DisksView::Empty;
    }
    let texts = &locale.texts().disks;
    let missing = locale.texts().common.missing;
    let system = overview
        .volumes
        .iter()
        .find(|volume| volume.letter == system_drive);
    let candidates = overview
        .scan
        .as_ref()
        .map_or(&[][..], |scan| &scan.candidates[..]);
    let safe = sum_of(candidates, Group::Safe);
    let review = sum_of(candidates, Group::Review);
    let bytes = |value: Option<u64>| {
        value.map_or_else(|| missing.to_owned(), |value| format::bytes(value, locale))
    };
    let scanned = overview.scan.as_ref().map(|scan| scan.total_bytes);
    let not_scanned = system
        .zip(scanned)
        .map(|(volume, scanned)| (volume.total_bytes - volume.free_bytes).saturating_sub(scanned));
    let has_scan = overview.scan.is_some();

    DisksView::Ready {
        kpis: vec![
            Kpi {
                key: "free",
                label: (texts.free_now)(&format!("{system_drive}:")),
                value: bytes(system.map(|volume| volume.free_bytes)),
                hint: None,
            },
            Kpi {
                key: "after",
                label: texts.free_after.to_owned(),
                value: bytes(
                    system
                        .filter(|_| has_scan)
                        .map(|volume| volume.free_bytes + safe),
                ),
                hint: None,
            },
            Kpi {
                key: "safe",
                label: texts.safe.to_owned(),
                value: bytes(has_scan.then_some(safe)),
                hint: None,
            },
            Kpi {
                key: "review",
                label: texts.review.to_owned(),
                value: bytes(has_scan.then_some(review)),
                hint: None,
            },
            Kpi {
                key: "notScanned",
                label: texts.not_scanned.to_owned(),
                value: bytes(not_scanned),
                hint: Some(texts.not_scanned_hint),
            },
        ],
        volumes: overview
            .volumes
            .iter()
            .map(|volume| volume_row(volume, locale))
            .collect(),
        drives: overview
            .physical_disks
            .iter()
            .enumerate()
            .map(|(index, drive)| drive_row(index, drive, locale))
            .collect(),
        scan_label: scan_label(Some(overview), status, locale),
        has_scan,
        recommendations: recommendation_groups(candidates, locale),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use vitals_ipc::{Candidate, CandidateKind, ScanResult, Volume};

    use super::*;
    use crate::ipc::IpcErrorKind;

    fn answered(free_bytes: u64) -> DisksOverview {
        DisksOverview {
            volumes: vec![Volume {
                letter: "C".to_owned(),
                label: String::new(),
                total_bytes: 1000,
                free_bytes,
            }],
            physical_disks: vec![],
            scan: None,
        }
    }

    fn failed() -> IpcError {
        IpcError {
            kind: IpcErrorKind::Timeout,
            message: "disks_overview".to_owned(),
        }
    }

    #[test]
    fn an_answer_replaces_the_overview_and_clears_the_error() {
        let mut shown = Shown::default();
        shown.take(Err(failed()));
        assert_eq!(shown.overview, None);
        assert_eq!(shown.error, Some(failed()));
        shown.take(Ok(answered(1)));
        shown.take(Ok(answered(2)));
        assert_eq!(shown.overview, Some(answered(2)));
        assert_eq!(shown.error, None);
    }

    #[test]
    fn an_error_keeps_the_last_overview() {
        let mut shown = Shown::default();
        shown.take(Ok(answered(1)));
        shown.take(Err(failed()));
        assert_eq!(shown.overview, Some(answered(1)));
        assert_eq!(shown.error, Some(failed()));
    }

    pub(super) fn candidate(path: &str, group: Group, bytes: u64) -> Candidate {
        Candidate::new(
            group,
            CandidateKind::PnpmStore,
            Some(PathBuf::from(path)),
            bytes,
        )
    }

    #[test]
    fn the_counters_show_what_the_safe_cleanup_would_free() {
        let gib = 1024 * 1024 * 1024;
        let overview = DisksOverview {
            volumes: vec![Volume {
                letter: "C".to_owned(),
                label: String::new(),
                total_bytes: 1000 * gib,
                free_bytes: 300 * gib,
            }],
            physical_disks: vec![],
            scan: Some(ScanResult {
                finished_at: 1_793_097_600,
                home: PathBuf::from(r"C:\Users\someone"),
                total_bytes: 200 * gib,
                files: 10,
                links: 0,
                unreadable: 0,
                tiles: vec![],
                candidates: vec![candidate(r"C:\a", Group::Safe, 9 * gib)],
            }),
        };
        let DisksView::Ready { kpis, volumes, .. } =
            disks_view(Some(&Ok(overview)), None, "C", Locale::En)
        else {
            panic!("not ready");
        };
        let value = |key| {
            kpis.iter()
                .find(|kpi| kpi.key == key)
                .unwrap()
                .value
                .clone()
        };
        assert_eq!(value("after"), "309.0 GB");
        assert_eq!(value("notScanned"), "500.0 GB");
        assert_eq!(volumes[0].used_percent, 70);
        assert_eq!(volumes[0].share, "70 %");
        assert_eq!(volumes[0].label, "C: · 70 % used");
        assert_eq!(volumes[0].ring, ring_of(70));
    }

    #[test]
    fn no_volume_and_no_drive_is_the_empty_state() {
        let overview = DisksOverview {
            volumes: vec![],
            physical_disks: vec![],
            scan: None,
        };
        assert_eq!(
            disks_view(Some(&Ok(overview)), None, "C", Locale::En),
            DisksView::Empty
        );
        assert_eq!(disks_view(None, None, "C", Locale::En), DisksView::Loading);
    }
}
