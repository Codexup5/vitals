//! Where a scan stands for the page, from the press of the button to the overview that holds what it found. The page is
//! not done with a scan when its status says so: until the overview is read again it still holds the old result.

use vitals_ipc::ScanStatus;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Step {
    #[default]
    Idle,
    /// Asked for; the core has not answered
    Asking,
    /// The core took the ask; no status has answered since
    Started,
    Running(ScanStatus),
    /// The scan ended; the overview read after it has not answered
    Reading,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScanWatch(Step);

impl ScanWatch {
    /// The button was pressed
    pub fn ask(&mut self) {
        self.0 = Step::Asking;
    }

    /// The core answered the ask; a failed one ends it
    pub fn asked(&mut self, is_taken: bool) {
        if self.0 == Step::Asking {
            self.0 = if is_taken { Step::Started } else { Step::Idle };
        }
    }

    /// An answer about the status, none for a failed read. `true` when the scan has just ended, so the overview is to
    /// be read again.
    #[must_use]
    pub fn told(&mut self, status: Option<ScanStatus>) -> bool {
        match (status.filter(|status| status.is_running), self.0) {
            (Some(status), _) => {
                self.0 = Step::Running(status);
                false
            }
            (None, Step::Started | Step::Running(_)) => {
                self.0 = Step::Reading;
                true
            }
            // while the ask is out, an idle status was read before the core took it
            (None, Step::Idle | Step::Asking | Step::Reading) => false,
        }
    }

    /// An overview answered
    pub fn read(&mut self) {
        if self.0 == Step::Reading {
            self.0 = Step::Idle;
        }
    }

    pub fn is_scanning(self) -> bool {
        self.0 != Step::Idle
    }

    /// How far a running scan is
    pub fn progress(self) -> Option<ScanStatus> {
        match self.0 {
            Step::Running(status) => Some(status),
            Step::Idle | Step::Asking | Step::Started | Step::Reading => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RUNNING: ScanStatus = ScanStatus {
        is_running: true,
        files: 1,
        bytes: 2,
    };
    const IDLE: ScanStatus = ScanStatus {
        is_running: false,
        ..RUNNING
    };

    fn asked() -> ScanWatch {
        let mut watch = ScanWatch::default();
        watch.ask();
        watch.asked(true);
        watch
    }

    #[test]
    fn a_scan_is_over_only_when_the_overview_after_it_has_answered() {
        let mut watch = ScanWatch::default();
        assert!(!watch.is_scanning());
        watch.ask();
        assert!(watch.is_scanning());
        watch.asked(true);
        assert!(watch.is_scanning());
        assert!(!watch.told(Some(RUNNING)));
        assert_eq!(watch.progress(), Some(RUNNING));
        assert!(watch.told(Some(IDLE)));
        assert!(watch.is_scanning());
        assert_eq!(watch.progress(), None);
        watch.read();
        assert!(!watch.is_scanning());
    }

    #[test]
    fn a_scan_that_ended_before_its_first_status_is_read_too() {
        let mut watch = asked();
        assert!(watch.told(Some(IDLE)));
        assert!(watch.is_scanning());
    }

    #[test]
    fn a_status_read_before_the_core_took_the_ask_ends_nothing() {
        let mut watch = ScanWatch::default();
        watch.ask();
        assert!(!watch.told(Some(IDLE)));
        // an overview that was on its way does not end it either
        watch.read();
        assert!(watch.is_scanning());
    }

    #[test]
    fn an_ask_the_core_refused_is_over() {
        let mut watch = ScanWatch::default();
        watch.ask();
        watch.asked(false);
        assert!(!watch.is_scanning());
    }

    #[test]
    fn a_status_that_fails_during_a_scan_reads_the_overview() {
        let mut watch = asked();
        assert!(!watch.told(Some(RUNNING)));
        assert!(watch.told(None));
        watch.read();
        assert!(!watch.is_scanning());
    }

    #[test]
    fn a_page_opened_during_a_scan_follows_it() {
        let mut watch = ScanWatch::default();
        assert!(!watch.told(Some(IDLE)));
        assert!(!watch.is_scanning());
        assert!(!watch.told(Some(RUNNING)));
        watch.asked(false);
        assert!(watch.is_scanning());
        watch.read();
        assert!(watch.is_scanning());
    }
}
