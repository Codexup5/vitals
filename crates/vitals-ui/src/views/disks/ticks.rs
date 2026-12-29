//! What is ticked for the cleanup: the safe items, plus what the user changed for this scan. The ticks are computed
//! from the scan, never copied out of it, so a refresh of the page cannot lose them.

use std::collections::BTreeMap;

use vitals_ipc::{Candidate, CandidateKind, Group, ScanResult};

use super::lists::is_shown;

/// The drive the verdict counts for
pub(super) const SYSTEM_DRIVE: &str = "C";

/// The user can tick it: the lists show it and it is not a disk image, which is compacted by hand.
fn can_tick(candidate: &Candidate) -> bool {
    is_shown(candidate) && candidate.kind != CandidateKind::Vhdx
}

/// Ticked until the user says otherwise: a safe item with something in it.
pub(super) fn is_safe_default(candidate: &Candidate) -> bool {
    can_tick(candidate) && candidate.group == Group::Safe && candidate.bytes > 0
}

/// An item without a path is pruned inside the disk image of Docker, which lies on the system drive.
fn is_on_system(candidate: &Candidate) -> bool {
    candidate.path.as_ref().is_none_or(|path| {
        path.to_string_lossy()
            .split_once(':')
            .is_some_and(|(drive, _)| drive.eq_ignore_ascii_case(SYSTEM_DRIVE))
    })
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ticks {
    /// `finished_at` of the scan the changes belong to; changes of another scan count for nothing
    scan: Option<i64>,
    /// The candidate id and whether the user left it ticked
    changed: BTreeMap<String, bool>,
}

impl Ticks {
    /// An item that is shown and is not a disk image: the user's change, else safe with something in it.
    pub fn is_ticked(&self, finished_at: i64, candidate: &Candidate) -> bool {
        let change = self
            .changed
            .get(&candidate.id)
            .filter(|_| self.scan == Some(finished_at));
        can_tick(candidate)
            && change
                .copied()
                .unwrap_or_else(|| is_safe_default(candidate))
    }

    /// The user's tick on one item of the scan that finished at `finished_at`.
    pub fn set(&mut self, finished_at: i64, id: &str, is_ticked: bool) {
        self.belong_to(finished_at);
        self.changed.insert(id.to_owned(), is_ticked);
    }

    /// Every safe item with something in it is ticked again; what else is ticked stays.
    pub fn tick_safe(&mut self, scan: &ScanResult) {
        self.belong_to(scan.finished_at);
        for candidate in scan.candidates.iter().filter(|item| is_safe_default(item)) {
            self.changed.remove(&candidate.id);
        }
    }

    /// The items of a finished run: what it left behind must not tick itself again.
    pub fn untick(&mut self, finished_at: i64, ids: &[String]) {
        self.belong_to(finished_at);
        self.changed
            .extend(ids.iter().map(|id| (id.clone(), false)));
    }

    /// The ids of the ticked items, in the order of the scan.
    pub fn ids(&self, scan: Option<&ScanResult>) -> Vec<String> {
        scan.map_or_else(Vec::new, |scan| {
            self.ticked(scan)
                .map(|candidate| candidate.id.clone())
                .collect()
        })
    }

    fn ticked<'a>(&'a self, scan: &'a ScanResult) -> impl Iterator<Item = &'a Candidate> {
        scan.candidates
            .iter()
            .filter(|candidate| self.is_ticked(scan.finished_at, candidate))
    }

    /// The changes made for another scan are dropped before one of this scan is kept.
    fn belong_to(&mut self, finished_at: i64) {
        if self.scan != Some(finished_at) {
            self.scan = Some(finished_at);
            self.changed.clear();
        }
    }
}

/// What the ticked items add up to
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Sum {
    pub count: usize,
    pub bytes: u64,
    /// "Up to" stands before the sum: a ticked item is an upper bound, or has no path
    pub is_upper_bound: bool,
    /// The bytes of the ticked items on drive C; an item without a path counts as one of them
    pub on_system: u64,
    /// "Up to" stands before what the drive will have free
    pub system_is_upper_bound: bool,
    /// Something ticked is not of the safe group
    pub has_own_files: bool,
}

pub fn sum_of_ticks(ticks: &Ticks, scan: Option<&ScanResult>) -> Sum {
    let mut sum = Sum::default();
    for candidate in scan.into_iter().flat_map(|scan| ticks.ticked(scan)) {
        let is_bound = candidate.is_upper_bound || candidate.path.is_none();
        sum.count += 1;
        sum.bytes += candidate.bytes;
        sum.is_upper_bound |= is_bound;
        sum.has_own_files |= candidate.group != Group::Safe;
        if is_on_system(candidate) {
            sum.on_system += candidate.bytes;
            sum.system_is_upper_bound |= is_bound;
        }
    }
    sum
}

#[cfg(test)]
pub(super) mod tests {
    use std::path::PathBuf;

    use vitals_ipc::{CandidateKind, Group};

    use super::*;

    pub const MIB: u64 = 1024 * 1024;
    pub const GIB: u64 = 1024 * MIB;
    /// `finished_at` of the scan of the cases, and of the one after it
    pub const SCAN: i64 = 1_798_531_200;
    pub const NEXT_SCAN: i64 = SCAN + 3600;

    fn item(group: Group, kind: CandidateKind, path: &str, bytes: u64) -> Candidate {
        Candidate::new(group, kind, Some(PathBuf::from(path)), bytes)
    }

    fn upper(candidate: Candidate) -> Candidate {
        Candidate {
            is_upper_bound: true,
            ..candidate
        }
    }

    pub fn a() -> Candidate {
        item(
            Group::Safe,
            CandidateKind::UserTemp,
            r"C:\Users\me\AppData\Local\Temp",
            3 * GIB,
        )
    }

    pub fn b() -> Candidate {
        upper(item(
            Group::Safe,
            CandidateKind::NpmCache,
            r"C:\Users\me\AppData\Local\npm-cache",
            5 * GIB,
        ))
    }

    pub fn c() -> Candidate {
        item(
            Group::Safe,
            CandidateKind::NextCache,
            r"D:\Code\app\.next\cache",
            2 * GIB,
        )
    }

    pub fn d() -> Candidate {
        item(
            Group::Safe,
            CandidateKind::Turbo,
            r"C:\Code\app\.turbo",
            MIB / 2,
        )
    }

    pub fn e() -> Candidate {
        Candidate {
            needs_admin: true,
            ..item(
                Group::Safe,
                CandidateKind::WindowsTemp,
                r"C:\Windows\Temp",
                0,
            )
        }
    }

    pub fn f() -> Candidate {
        upper(item(
            Group::Review,
            CandidateKind::StaleNodeModules,
            r"C:\Code\old\node_modules",
            4 * GIB,
        ))
    }

    pub fn g() -> Candidate {
        upper(item(
            Group::Review,
            CandidateKind::Vhdx,
            r"C:\Users\me\AppData\Local\Docker\wsl\disk\docker_data.vhdx",
            20 * GIB,
        ))
    }

    pub fn items() -> Vec<Candidate> {
        vec![a(), b(), c(), d(), e(), f(), g()]
    }

    pub fn scan(finished_at: i64, candidates: Vec<Candidate>) -> ScanResult {
        ScanResult {
            finished_at,
            home: PathBuf::from(r"C:\Users\me"),
            total_bytes: 200 * GIB,
            files: 10,
            links: 0,
            unreadable: 0,
            tiles: vec![],
            candidates,
        }
    }

    pub fn ids_of(candidates: &[Candidate]) -> Vec<String> {
        candidates
            .iter()
            .map(|candidate| candidate.id.clone())
            .collect()
    }

    fn ticked(ticks: &Ticks, scan: &ScanResult) -> Vec<String> {
        ticks.ids(Some(scan))
    }

    #[test]
    fn a_fresh_scan_ticks_the_shown_safe_items_with_something_in_them() {
        let scan = scan(SCAN, items());
        let ticks = Ticks::default();
        assert_eq!(ticked(&ticks, &scan), ids_of(&[a(), b(), c()]));
        for candidate in [a(), b(), c()] {
            assert!(ticks.is_ticked(SCAN, &candidate), "{}", candidate.id);
        }
        for candidate in [d(), e(), f(), g()] {
            assert!(!ticks.is_ticked(SCAN, &candidate), "{}", candidate.id);
        }
    }

    #[test]
    fn an_item_that_is_not_shown_is_never_ticked() {
        let scan = scan(SCAN, items());
        let mut ticks = Ticks::default();
        ticks.set(SCAN, &d().id, true);
        assert!(!ticks.is_ticked(SCAN, &d()));
        assert_eq!(ticked(&ticks, &scan), ids_of(&[a(), b(), c()]));
    }

    #[test]
    fn a_disk_image_is_never_ticked() {
        let scan = scan(SCAN, items());
        let mut ticks = Ticks::default();
        ticks.set(SCAN, &g().id, true);
        assert!(!ticks.is_ticked(SCAN, &g()));
        assert_eq!(ticked(&ticks, &scan), ids_of(&[a(), b(), c()]));
    }

    #[test]
    fn an_item_that_needs_admin_is_shown_so_the_user_can_tick_it() {
        let scan = scan(SCAN, items());
        let mut ticks = Ticks::default();
        ticks.set(SCAN, &e().id, true);
        assert!(ticks.is_ticked(SCAN, &e()));
        assert_eq!(ticked(&ticks, &scan), ids_of(&[a(), b(), c(), e()]));
    }

    #[test]
    fn the_changes_stay_when_the_same_scan_is_read_again() {
        let mut ticks = Ticks::default();
        ticks.set(SCAN, &b().id, false);
        ticks.set(SCAN, &f().id, true);
        let again = scan(SCAN, items());
        assert_eq!(ticked(&ticks, &again), ids_of(&[a(), c(), f()]));
    }

    #[test]
    fn the_changes_of_another_scan_count_for_nothing() {
        let mut ticks = Ticks::default();
        ticks.set(SCAN, &b().id, false);
        ticks.set(SCAN, &f().id, true);
        let next = scan(NEXT_SCAN, items());
        assert_eq!(ticked(&ticks, &next), ids_of(&[a(), b(), c()]));
        // a change made for the new scan does not bring the old ones back with it
        ticks.set(NEXT_SCAN, &f().id, true);
        assert_eq!(ticked(&ticks, &next), ids_of(&[a(), b(), c(), f()]));
    }

    #[test]
    fn what_a_run_left_behind_stays_unticked_until_the_next_scan() {
        let mut ticks = Ticks::default();
        ticks.untick(SCAN, &ids_of(&[a(), b()]));
        let remainder = Candidate { bytes: GIB, ..a() };
        let left = scan(SCAN, vec![remainder, b(), c(), d(), e(), f(), g()]);
        assert_eq!(ticked(&ticks, &left), ids_of(&[c()]));
        let next = scan(NEXT_SCAN, items());
        assert_eq!(ticked(&ticks, &next), ids_of(&[a(), b(), c()]));
    }

    #[test]
    fn ticking_the_safe_ones_keeps_what_else_is_ticked() {
        let scan = scan(SCAN, items());
        let mut ticks = Ticks::default();
        for candidate in [a(), b(), c()] {
            ticks.set(SCAN, &candidate.id, false);
        }
        ticks.set(SCAN, &f().id, true);
        assert_eq!(ticked(&ticks, &scan), ids_of(&[f()]));
        ticks.tick_safe(&scan);
        assert_eq!(ticked(&ticks, &scan), ids_of(&[a(), b(), c(), f()]));
    }

    #[test]
    fn no_scan_ticks_nothing() {
        let mut ticks = Ticks::default();
        ticks.set(SCAN, &a().id, true);
        assert_eq!(ticks.ids(None), Vec::<String>::new());
        assert_eq!(sum_of_ticks(&ticks, None), Sum::default());
    }

    #[test]
    fn the_sum_says_what_is_an_upper_bound_and_what_lies_on_the_system_drive() {
        let scan = scan(SCAN, items());
        let mut ticks = Ticks::default();
        let safe = Sum {
            count: 3,
            bytes: 10 * GIB,
            is_upper_bound: true,
            on_system: 8 * GIB,
            system_is_upper_bound: true,
            has_own_files: false,
        };
        assert_eq!(sum_of_ticks(&ticks, Some(&scan)), safe);
        ticks.set(SCAN, &f().id, true);
        assert_eq!(
            sum_of_ticks(&ticks, Some(&scan)),
            Sum {
                count: 4,
                bytes: 14 * GIB,
                on_system: 12 * GIB,
                has_own_files: true,
                ..safe
            }
        );
    }

    #[test]
    fn a_bound_on_another_drive_leaves_what_the_system_drive_frees_exact() {
        let scan = scan(SCAN, vec![a(), upper(c())]);
        assert_eq!(
            sum_of_ticks(&Ticks::default(), Some(&scan)),
            Sum {
                count: 2,
                bytes: 5 * GIB,
                is_upper_bound: true,
                on_system: 3 * GIB,
                system_is_upper_bound: false,
                has_own_files: false,
            }
        );
    }

    #[test]
    fn a_path_in_lower_case_is_on_the_system_drive_and_so_is_no_path() {
        let lower = item(Group::Safe, CandidateKind::ShaderCache, r"c:\cache", GIB);
        let pathless = Candidate::new(Group::Safe, CandidateKind::DockerDangling, None, 2 * GIB);
        let scan = scan(SCAN, vec![lower, c(), pathless]);
        assert_eq!(
            sum_of_ticks(&Ticks::default(), Some(&scan)),
            Sum {
                count: 3,
                bytes: 5 * GIB,
                is_upper_bound: true,
                on_system: 3 * GIB,
                system_is_upper_bound: true,
                has_own_files: false,
            }
        );
    }
}
