//! The groups of the folders and the tiles of the map. The tiles the cases of this module and of the words about a group
//! are built of are made here.

use std::path::PathBuf;

use vitals_ipc::{CandidateKind, Group};

use super::*;
use crate::views::disks::ticks::tests::GIB;

const HOME: &str = r"C:\Users\me";

pub(super) fn tile(label: &str, category: Category, bytes: u64) -> Tile {
    Tile {
        path: PathBuf::from(format!(r"{HOME}\{label}")),
        label: label.to_owned(),
        bytes,
        category,
        is_rest: false,
    }
}

/// Small folders of one category folded into one tile, the way the core sends them
pub(super) fn folded(category: Category, bytes: u64) -> Tile {
    Tile {
        path: PathBuf::from(HOME),
        label: String::new(),
        bytes,
        category,
        is_rest: true,
    }
}

/// The own files of a folder whose subfolders have tiles of their own
pub(super) fn rest_of(label: &str, category: Category, bytes: u64) -> Tile {
    Tile {
        is_rest: true,
        ..tile(label, category, bytes)
    }
}

pub(super) fn item(kind: CandidateKind, path: &str, bytes: u64) -> Candidate {
    Candidate::new(Group::Safe, kind, Some(PathBuf::from(path)), bytes)
}

fn group_in_map(tile: Tile) -> FolderGroup {
    let map = folder_map(&[tile], &[], Locale::En);
    assert_eq!(map.len(), 1);
    map[0].group
}

fn assert_groups(cases: &[(&str, Category, FolderGroup)]) {
    for (label, category, group) in cases {
        assert_eq!(
            group_in_map(tile(label, *category, GIB)),
            *group,
            "{label} {category:?}"
        );
    }
}

pub(super) fn about(group: FolderGroup, tiles: &[Tile], candidates: &[Candidate]) -> GroupAbout {
    about_of(group, tiles, candidates, Locale::En).unwrap()
}

pub(super) fn npm_cache() -> Tile {
    tile(r"AppData\Local\npm-cache", Category::PackageCaches, 9 * GIB)
}

#[test]
fn every_rule_puts_its_folders_in_its_group() {
    use Category as C;
    use FolderGroup as G;
    assert_groups(&[
        (r"AppData\Local\Docker", C::Other, G::Docker),
        (r".DOCKER\desktop", C::DevTools, G::Docker),
        ("Downloads", C::Other, G::Downloads),
        (r"DOWNLOADS\old", C::DocumentsMedia, G::Downloads),
        ("Pictures", C::DocumentsMedia, G::Media),
        (r"VIDEOS\trip", C::DocumentsMedia, G::Media),
        ("Music", C::Other, G::Media),
        (r".ollama\models", C::AiModels, G::AiModels),
        (r"APPDATA\Local\LM-Studio", C::AiModels, G::AiModels),
        (r"AppData\Local\pnpm", C::PackageCaches, G::Caches),
        (r".NUGET\packages", C::PackageCaches, G::Caches),
        (r"AppData\Local\Temp", C::Other, G::Caches),
        (r"APPDATA\LOCAL\TEMP\build", C::System, G::Caches),
        (r"AppData\Local\NVIDIA", C::Other, G::Caches),
        (r"appdata\local\nvidia\DXCache", C::Other, G::Caches),
        (r"AppData\Local\D3DSCache", C::Other, G::Caches),
        (r"appdata\local\d3dscache\a1", C::System, G::Caches),
        (r"Desktop\Code", C::CodeProjects, G::Projects),
        (r"SOURCE\repos", C::CodeProjects, G::Projects),
        ("Documents", C::DocumentsMedia, G::Documents),
        (r"DESKTOP\scans", C::DocumentsMedia, G::Documents),
        ("scoop", C::DevTools, G::Programs),
        (r"GO\pkg", C::Sdks, G::Programs),
        ("Windows Kits", C::System, G::Programs),
        (r"AppData\Roaming\Slack", C::Other, G::Programs),
        ("APPDATA", C::Other, G::Programs),
        (".gradle", C::Other, G::Programs),
        (r".Android\avd", C::Other, G::Programs),
        ("Games", C::Other, G::Other),
        (r"DESKTOP\.hidden", C::Other, G::Other),
    ]);
}

#[test]
fn the_first_rule_that_matches_wins() {
    use Category as C;
    use FolderGroup as G;
    assert_groups(&[
        (r"AppData\Local\Docker\wsl", C::PackageCaches, G::Docker),
        (r"Downloads\repo", C::CodeProjects, G::Downloads),
        (r"Downloads\models", C::AiModels, G::Downloads),
        (r"Pictures\models", C::AiModels, G::Media),
        (r"AppData\Local\Temp\model", C::AiModels, G::AiModels),
        (r".cache\code", C::CodeProjects, G::Projects),
    ]);
}

#[test]
fn a_sibling_with_a_common_prefix_is_not_under_the_folder() {
    use Category as C;
    use FolderGroup as G;
    assert_groups(&[
        ("Downloads2", C::Other, G::Other),
        ("AppData2", C::Other, G::Other),
        (r"AppData\Local\Docker-tools", C::Other, G::Programs),
        (r"AppData\Local\Templates", C::Other, G::Programs),
    ]);
}

#[test]
fn a_folded_tile_goes_by_its_category_only() {
    use FolderGroup as G;
    let groups: Vec<FolderGroup> = Category::ALL
        .into_iter()
        .map(|category| group_in_map(folded(category, GIB)))
        .collect();
    assert_eq!(
        groups,
        [
            G::Documents,
            G::Programs,
            G::Projects,
            G::Programs,
            G::AiModels,
            G::Caches,
            G::Programs,
            G::Other,
        ]
    );
}

#[test]
fn the_own_files_of_a_folder_go_by_its_path() {
    let rest = rest_of("Downloads", Category::Other, GIB);
    assert_eq!(group_in_map(rest), FolderGroup::Downloads);
}

#[test]
fn the_groups_add_up_to_the_tiles() {
    let tiles = [
        tile("Documents", Category::DocumentsMedia, 3 * GIB),
        tile("Downloads", Category::Other, 5 * GIB),
        tile(r"Downloads\old", Category::Other, 2 * GIB),
        npm_cache(),
        folded(Category::PackageCaches, GIB),
        folded(Category::Other, 4 * GIB),
    ];
    let map = folder_map(&tiles, &[], Locale::En);
    let size = |group| {
        map.iter()
            .find(|tile| tile.group == group)
            .map(|tile| tile.size.clone())
    };
    assert_eq!(size(FolderGroup::Documents).as_deref(), Some("3.0 GB"));
    assert_eq!(size(FolderGroup::Downloads).as_deref(), Some("7.0 GB"));
    assert_eq!(size(FolderGroup::Caches).as_deref(), Some("10.0 GB"));
    assert_eq!(size(FolderGroup::Other).as_deref(), Some("4.0 GB"));
    assert_eq!(map.len(), 4);
    let shown: f64 = map
        .iter()
        .filter_map(|tile| tile.size.strip_suffix(" GB")?.parse::<f64>().ok())
        .sum();
    let scanned: u64 = tiles.iter().map(|tile| tile.bytes).sum();
    assert_eq!(scanned, 24 * GIB);
    assert!((shown - 24.0).abs() < 1e-9, "{shown}");
}
