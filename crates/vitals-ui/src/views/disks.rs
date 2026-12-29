//! What the disks screen shows, computed from the answers of the core: a module for each block, the answer the page
//! holds and the time of the last scan.

use vitals_ipc::DisksOverview;

use crate::format;
use crate::i18n::Locale;
use crate::ipc::IpcError;

pub mod cleanup;
pub mod hardware;
pub mod lists;
pub mod map;
pub mod scan;
pub mod squarify;
pub mod ticks;
pub mod verdict;

pub use hardware::{DriveRow, VolumeRow, hardware_rows};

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

/// What stands on the page, by what the core has answered. A refresh that fails adds its banner and changes none of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageState {
    /// No answer yet: still blocks
    Loading,
    /// The first read failed: the banner alone
    Failed,
    /// Never scanned: the verdict asks for a scan, the lists and the map are not there
    Unscanned,
    Ready,
}

impl Shown {
    pub fn state(&self) -> PageState {
        match &self.overview {
            Some(overview) if overview.scan.is_some() => PageState::Ready,
            Some(_) => PageState::Unscanned,
            None if self.error.is_some() => PageState::Failed,
            None => PageState::Loading,
        }
    }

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

/// When the last scan finished, or that there was none
pub fn scan_label(overview: Option<&DisksOverview>, locale: Locale) -> String {
    let texts = &locale.texts().disks;
    let Some(scan) = overview.and_then(|overview| overview.scan.as_ref()) else {
        return texts.scan_never.to_owned();
    };
    let finished = format::local_time(scan.finished_at).map_or_else(
        || locale.texts().common.missing.to_owned(),
        |time| format::date_time(time, locale),
    );
    (texts.scan_last)(&finished)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use vitals_ipc::{Candidate, CandidateKind, Group, Volume};

    use super::*;
    use crate::ipc::IpcErrorKind;
    use crate::views::disks::ticks::tests::{SCAN, items, scan};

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
    fn the_page_is_loading_or_failed_until_the_first_overview() {
        let mut shown = Shown::default();
        assert_eq!(shown.state(), PageState::Loading);
        shown.take(Err(failed()));
        assert_eq!(shown.state(), PageState::Failed);
    }

    #[test]
    fn an_overview_says_whether_there_was_a_scan_and_a_failed_refresh_changes_nothing() {
        let mut shown = Shown::default();
        shown.take(Ok(answered(1)));
        assert_eq!(shown.state(), PageState::Unscanned);
        shown.take(Err(failed()));
        assert_eq!(shown.state(), PageState::Unscanned);
        shown.take(Ok(DisksOverview {
            scan: Some(scan(SCAN, items())),
            ..answered(1)
        }));
        assert_eq!(shown.state(), PageState::Ready);
        shown.take(Err(failed()));
        assert_eq!(shown.state(), PageState::Ready);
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
}
