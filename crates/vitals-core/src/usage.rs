//! What fills a volume, from the last saved home scan and the totals of the volume; nothing is scanned here.

use std::path::Path;

use vitals_ipc::{Candidate, CandidateKind, Category, DiskUsage, Group, ScanResult};

/// The shares of the volume `letter`: with `free` they sum to `total`.
///
/// Windows and programs are the remainder of the used space, so a scan older than the free space still adds up: the
/// other shares are cut to what is used, in the order reclaim, code, files.
pub fn usage_of(letter: &str, total: u64, free: u64, scan: &ScanResult) -> DiskUsage {
    let used = total.saturating_sub(free);
    let counted: Vec<&Candidate> = scan
        .candidates
        .iter()
        .filter(|candidate| {
            candidate.group == Group::Safe
                && candidate
                    .path
                    .as_deref()
                    .is_some_and(|path| is_on(path, letter))
        })
        .collect();
    let (code, files) = if is_on(&scan.home, letter) {
        (code_of(scan, &counted), files_of(scan))
    } else {
        (0, 0)
    };
    let reclaim_bytes = sum(counted.iter().map(|candidate| candidate.bytes)).min(used);
    let after_reclaim = used.saturating_sub(reclaim_bytes);
    let code_bytes = code.min(after_reclaim);
    let after_code = after_reclaim.saturating_sub(code_bytes);
    let files_bytes = files.min(after_code);
    DiskUsage {
        system_bytes: after_code.saturating_sub(files_bytes),
        code_bytes,
        files_bytes,
        reclaim_bytes,
        is_upper_bound: counted.iter().any(|candidate| candidate.is_upper_bound),
        scanned_at: scan.finished_at,
    }
}

/// The developer tiles, less the caches among them that already count as space to free.
fn code_of(scan: &ScanResult, counted: &[&Candidate]) -> u64 {
    let tiles = sum(scan
        .tiles
        .iter()
        .filter(|tile| {
            matches!(
                tile.category,
                Category::DevTools
                    | Category::CodeProjects
                    | Category::Sdks
                    | Category::AiModels
                    | Category::PackageCaches
            )
        })
        .map(|tile| tile.bytes));
    let caches = sum(counted
        .iter()
        .filter(|candidate| {
            matches!(
                candidate.kind,
                CandidateKind::PnpmStore
                    | CandidateKind::NpmCache
                    | CandidateKind::NextCache
                    | CandidateKind::Turbo
            ) && candidate
                .path
                .as_deref()
                .is_some_and(|path| below(path, &scan.home).is_some())
        })
        .map(|candidate| candidate.bytes));
    tiles.saturating_sub(caches)
}

/// Documents and media, and what no category claims outside `AppData`, where programs keep their data.
fn files_of(scan: &ScanResult) -> u64 {
    sum(scan
        .tiles
        .iter()
        .filter(|tile| match tile.category {
            Category::DocumentsMedia => true,
            Category::Other => !is_app_data(&tile.path, &scan.home),
            _ => false,
        })
        .map(|tile| tile.bytes))
}

fn is_app_data(path: &Path, home: &Path) -> bool {
    below(path, home).is_some_and(|parts| parts.first().is_some_and(|first| first == "appdata"))
}

fn sum(bytes: impl Iterator<Item = u64>) -> u64 {
    bytes.fold(0, u64::saturating_add)
}

fn is_on(path: &Path, letter: &str) -> bool {
    path.to_string_lossy()
        .split_once(':')
        .is_some_and(|(drive, _)| drive.eq_ignore_ascii_case(letter))
}

fn lower_parts(path: &Path) -> Vec<String> {
    path.components()
        .map(|component| component.as_os_str().to_string_lossy().to_lowercase())
        .collect()
}

/// The folders of `path` under `home`, lower case, as Windows compares names; `None` outside it.
fn below(path: &Path, home: &Path) -> Option<Vec<String>> {
    lower_parts(path)
        .strip_prefix(lower_parts(home).as_slice())
        .map(<[String]>::to_vec)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use vitals_ipc::Tile;

    use super::*;

    const HOME: &str = r"C:\Users\someone";

    fn tile(relative: &str, category: Category, bytes: u64) -> Tile {
        Tile {
            path: PathBuf::from(HOME).join(relative),
            label: relative.to_owned(),
            bytes,
            category,
            is_rest: false,
        }
    }

    fn safe(kind: CandidateKind, path: &str, bytes: u64) -> Candidate {
        Candidate::new(Group::Safe, kind, Some(PathBuf::from(path)), bytes)
    }

    fn scan() -> ScanResult {
        let mut windows_temp = safe(CandidateKind::WindowsTemp, r"C:\Windows\Temp", 5);
        windows_temp.is_upper_bound = true;
        ScanResult {
            finished_at: 1_700_000_000,
            home: PathBuf::from(HOME),
            total_bytes: 300,
            files: 7,
            links: 0,
            unreadable: 0,
            tiles: vec![
                tile(".vscode", Category::DevTools, 60),
                tile("code", Category::CodeProjects, 80),
                tile(r"AppData\Local\pnpm", Category::PackageCaches, 30),
                tile("Documents", Category::DocumentsMedia, 70),
                tile("stuff", Category::Other, 10),
                tile(r"AppData\Local\Temp", Category::System, 20),
                tile(r"AppData\Local\Discord", Category::Other, 30),
            ],
            candidates: vec![
                safe(
                    CandidateKind::PnpmStore,
                    r"C:\Users\someone\AppData\Local\pnpm\store",
                    10,
                ),
                safe(
                    CandidateKind::UserTemp,
                    r"C:\Users\someone\AppData\Local\Temp",
                    6,
                ),
                windows_temp,
                Candidate::new(Group::Safe, CandidateKind::DockerDangling, None, 50),
            ],
        }
    }

    fn shares(usage: &DiskUsage) -> [u64; 4] {
        [
            usage.reclaim_bytes,
            usage.code_bytes,
            usage.files_bytes,
            usage.system_bytes,
        ]
    }

    #[test]
    fn the_shares_of_the_system_volume() {
        let usage = usage_of("c", 500, 40, &scan());
        assert_eq!(shares(&usage), [21, 160, 80, 199]);
        assert!(usage.is_upper_bound);
        assert_eq!(usage.scanned_at, 1_700_000_000);
    }

    #[test]
    fn a_home_on_another_volume_adds_no_code_and_no_files() {
        let mut scan = scan();
        scan.home = PathBuf::from(r"D:\Users\someone");
        let usage = usage_of("C", 500, 40, &scan);
        assert_eq!(shares(&usage), [21, 0, 0, 439]);
    }

    #[test]
    fn a_scan_larger_than_the_used_space_still_sums_to_it() {
        assert_eq!(shares(&usage_of("C", 200, 50, &scan())), [21, 129, 0, 0]);
        assert_eq!(shares(&usage_of("C", 250, 50, &scan())), [21, 160, 19, 0]);
        assert_eq!(shares(&usage_of("C", 50, 40, &scan())), [10, 0, 0, 0]);
        assert_eq!(shares(&usage_of("C", 40, 50, &scan())), [0, 0, 0, 0]);
    }

    #[test]
    fn a_candidate_to_review_or_without_a_path_is_left_out() {
        let mut scan = scan();
        let mut review = Candidate::new(
            Group::Review,
            CandidateKind::NpmCache,
            Some(PathBuf::from(r"C:\Users\someone\AppData\Local\npm-cache")),
            40,
        );
        review.is_upper_bound = true;
        let mut pathless = Candidate::new(Group::Safe, CandidateKind::DockerBuildCache, None, 40);
        pathless.is_upper_bound = true;
        scan.candidates = vec![review, pathless];
        let usage = usage_of("C", 500, 40, &scan);
        assert_eq!(shares(&usage), [0, 170, 80, 210]);
        assert!(!usage.is_upper_bound);
    }
}
