//! The folder map of the Disks page as data: the tiles of the scan made into nine groups, each with a word that says
//! what to do with it.

use vitals_ipc::{Candidate, Category, Group, Tile};

use super::lists::is_shown;
use super::squarify::{Rect, squarify};
use crate::format;
use crate::i18n::Locale;
use crate::texts::DisksPage;

/// The box the groups are laid out in: its sides give the shape the map is drawn for
const BOX_WIDTH: f64 = 130.0;
const BOX_HEIGHT: f64 = 100.0;
/// In the layout alone a group weighs at least this part of the whole, a fiftieth, so that it can be pressed
const SMALLEST_PART: u64 = 50;
const FOLDERS_SHOWN: usize = 3;

/// The groups of the map, in the order of the group texts
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderGroup {
    Projects,
    Documents,
    Media,
    Downloads,
    Docker,
    Programs,
    AiModels,
    Caches,
    Other,
}

impl FolderGroup {
    pub const ALL: [Self; 9] = [
        Self::Projects,
        Self::Documents,
        Self::Media,
        Self::Downloads,
        Self::Docker,
        Self::Programs,
        Self::AiModels,
        Self::Caches,
        Self::Other,
    ];
}

/// What to do with a group
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fate {
    Safe,
    Check,
    Keep,
}

impl Fate {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Safe => "safe",
            Self::Check => "check",
            Self::Keep => "keep",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MapTile {
    pub group: FolderGroup,
    pub name: &'static str,
    pub size: String,
    pub word: &'static str,
    pub fate: Fate,
    /// What a screen reader says: the name, the size and the word
    pub label: String,
    /// In percent of the map
    pub position: Rect,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupFolder {
    /// The path from the home
    pub name: String,
    pub path: String,
    pub size: String,
}

/// What the map says about the chosen group
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupAbout {
    pub name: &'static str,
    pub word: &'static str,
    pub fate: Fate,
    pub sentence: String,
    /// The biggest ones, biggest first
    pub folders: Vec<GroupFolder>,
}

/// What the safe cleanup would free in the folders of a group
#[derive(Debug, Clone, Copy, Default)]
struct Freeable {
    bytes: u64,
    is_upper_bound: bool,
}

/// The path is the folder or lies in it, whatever the case; a sibling with a common prefix does not
fn is_inside(path: &str, folder: &str) -> bool {
    let child = path.to_lowercase();
    let parent = folder.to_lowercase();
    child == parent || child.starts_with(&format!("{parent}\\"))
}

fn is_under(label: &str, folders: &[&str]) -> bool {
    folders.iter().any(|folder| is_inside(label, folder))
}

/// The first rule that holds wins. A folded tile has no label, so it goes by its category.
fn group_of(tile: &Tile) -> FolderGroup {
    let label = tile.label.to_lowercase();
    match tile.category {
        _ if is_under(&label, &[r"appdata\local\docker", ".docker"]) => FolderGroup::Docker,
        _ if is_under(&label, &["downloads"]) => FolderGroup::Downloads,
        _ if is_under(&label, &["pictures", "videos", "music"]) => FolderGroup::Media,
        Category::AiModels => FolderGroup::AiModels,
        Category::PackageCaches => FolderGroup::Caches,
        _ if is_under(
            &label,
            &[
                r"appdata\local\temp",
                r"appdata\local\nvidia",
                r"appdata\local\d3dscache",
            ],
        ) =>
        {
            FolderGroup::Caches
        }
        Category::CodeProjects => FolderGroup::Projects,
        Category::DocumentsMedia => FolderGroup::Documents,
        Category::DevTools | Category::Sdks | Category::System => FolderGroup::Programs,
        Category::Other if is_under(&label, &["appdata"]) || label.starts_with('.') => {
            FolderGroup::Programs
        }
        Category::Other => FolderGroup::Other,
    }
}

/// The groups that have a tile, in the order of `FolderGroup::ALL`, each with its tiles
fn grouped(tiles: &[Tile]) -> Vec<(FolderGroup, Vec<&Tile>)> {
    FolderGroup::ALL
        .into_iter()
        .filter_map(|group| {
            let members: Vec<&Tile> = tiles
                .iter()
                .filter(|tile| group_of(tile) == group)
                .collect();
            (!members.is_empty()).then_some((group, members))
        })
        .collect()
}

fn bytes_of(tiles: &[&Tile]) -> u64 {
    tiles.iter().map(|tile| tile.bytes).sum()
}

/// The shown safe items that lie in one of these folders or around it. A folded tile is left out: its path is the
/// home, which lies around every item.
fn freeable(tiles: &[&Tile], candidates: &[Candidate]) -> Freeable {
    candidates
        .iter()
        .filter(|item| item.group == Group::Safe && item.bytes > 0 && is_shown(item))
        .filter(|item| {
            item.path.as_ref().is_some_and(|path| {
                let path = path.to_string_lossy();
                tiles
                    .iter()
                    .filter(|tile| !tile.label.is_empty())
                    .any(|tile| {
                        let folder = tile.path.to_string_lossy();
                        is_inside(&path, &folder) || is_inside(&folder, &path)
                    })
            })
        })
        .fold(Freeable::default(), |sum, item| Freeable {
            bytes: sum.bytes + item.bytes,
            is_upper_bound: sum.is_upper_bound || item.is_upper_bound,
        })
}

fn fate_of(group: FolderGroup, freeable: Freeable) -> Fate {
    match group {
        FolderGroup::Projects
        | FolderGroup::Documents
        | FolderGroup::Media
        | FolderGroup::Programs => Fate::Keep,
        FolderGroup::Caches if freeable.bytes > 0 => Fate::Safe,
        FolderGroup::Downloads
        | FolderGroup::Docker
        | FolderGroup::AiModels
        | FolderGroup::Caches
        | FolderGroup::Other => Fate::Check,
    }
}

fn word_of(fate: Fate, texts: &DisksPage) -> &'static str {
    match fate {
        Fate::Safe => texts.fate_safe,
        Fate::Check => texts.fate_check,
        Fate::Keep => texts.fate_keep,
    }
}

pub fn folder_map(tiles: &[Tile], candidates: &[Candidate], locale: Locale) -> Vec<MapTile> {
    let texts = &locale.texts().disks;
    let groups = grouped(tiles);
    let sizes: Vec<u64> = groups
        .iter()
        .map(|(_, members)| bytes_of(members))
        .collect();
    let smallest = sizes.iter().sum::<u64>() / SMALLEST_PART;
    let weights: Vec<u64> = sizes.iter().map(|size| (*size).max(smallest)).collect();
    let bounds = Rect {
        x: 0.0,
        y: 0.0,
        width: BOX_WIDTH,
        height: BOX_HEIGHT,
    };
    squarify(&weights, bounds)
        .into_iter()
        .filter_map(|(index, rect)| groups.get(index).map(|group| (group, rect)))
        .map(|((group, members), rect)| {
            let fate = fate_of(*group, freeable(members, candidates));
            let name = texts.group_names[*group as usize];
            let size = format::bytes(bytes_of(members), locale);
            let word = word_of(fate, texts);
            MapTile {
                group: *group,
                name,
                label: format!("{name}, {size}, {word}"),
                size,
                word,
                fate,
                position: Rect {
                    x: rect.x / BOX_WIDTH * 100.0,
                    y: rect.y / BOX_HEIGHT * 100.0,
                    width: rect.width / BOX_WIDTH * 100.0,
                    height: rect.height / BOX_HEIGHT * 100.0,
                },
            }
        })
        .collect()
}

/// Nothing for a group the scan has no tile of.
pub fn about_of(
    group: FolderGroup,
    tiles: &[Tile],
    candidates: &[Candidate],
    locale: Locale,
) -> Option<GroupAbout> {
    let texts = &locale.texts().disks;
    let (_, members) = grouped(tiles)
        .into_iter()
        .find(|(known, _)| *known == group)?;
    let freeable = freeable(&members, candidates);
    let fate = fate_of(group, freeable);
    // the group is bigger than what Vitals deletes, so the sentence names the part
    let sentence = if fate == Fate::Safe {
        let size = format::bytes(freeable.bytes, locale);
        let sum = if freeable.is_upper_bound {
            (texts.up_to)(&size)
        } else {
            size
        };
        (texts.caches_can_free)(&sum)
    } else {
        texts.group_sentences[group as usize].to_owned()
    };
    // only a path of the scan can be revealed, and a rest is not a folder of its own
    let mut folders: Vec<&Tile> = members.into_iter().filter(|tile| !tile.is_rest).collect();
    folders.sort_by_key(|tile| std::cmp::Reverse(tile.bytes));
    Some(GroupAbout {
        name: texts.group_names[group as usize],
        word: word_of(fate, texts),
        fate,
        sentence,
        folders: folders
            .into_iter()
            .take(FOLDERS_SHOWN)
            .map(|tile| GroupFolder {
                name: tile.label.clone(),
                path: tile.path.display().to_string(),
                size: format::bytes(tile.bytes, locale),
            })
            .collect(),
    })
}

/// The group chosen before the user presses one: the caches when the scan has them, else the biggest.
pub fn first_choice(tiles: &[Tile]) -> Option<FolderGroup> {
    let groups = grouped(tiles);
    groups
        .iter()
        .find(|(group, _)| *group == FolderGroup::Caches)
        .or_else(|| groups.iter().max_by_key(|(_, members)| bytes_of(members)))
        .map(|(group, _)| *group)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use vitals_ipc::{CandidateKind, Group};

    use super::*;
    use crate::views::disks::ticks::tests::{GIB, MIB, a, b, c, d, e, f};

    const HOME: &str = r"C:\Users\me";

    fn tile(label: &str, category: Category, bytes: u64) -> Tile {
        Tile {
            path: PathBuf::from(format!(r"{HOME}\{label}")),
            label: label.to_owned(),
            bytes,
            category,
            is_rest: false,
        }
    }

    /// Small folders of one category folded into one tile, the way the core sends them
    fn folded(category: Category, bytes: u64) -> Tile {
        Tile {
            path: PathBuf::from(HOME),
            label: String::new(),
            bytes,
            category,
            is_rest: true,
        }
    }

    /// The own files of a folder whose subfolders have tiles of their own
    fn rest_of(label: &str, category: Category, bytes: u64) -> Tile {
        Tile {
            is_rest: true,
            ..tile(label, category, bytes)
        }
    }

    fn item(kind: CandidateKind, path: &str, bytes: u64) -> Candidate {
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

    fn about(group: FolderGroup, tiles: &[Tile], candidates: &[Candidate]) -> GroupAbout {
        about_of(group, tiles, candidates, Locale::En).unwrap()
    }

    fn npm_cache() -> Tile {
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

    #[test]
    fn each_group_says_its_name_what_to_do_and_why() {
        let tiles = [
            tile(r"Desktop\Code", Category::CodeProjects, GIB),
            tile("Documents", Category::DocumentsMedia, GIB),
            tile("Pictures", Category::DocumentsMedia, GIB),
            tile("Downloads", Category::Other, GIB),
            tile(".docker", Category::DevTools, GIB),
            tile("scoop", Category::DevTools, GIB),
            tile(".ollama", Category::AiModels, GIB),
            npm_cache(),
            tile("Games", Category::Other, GIB),
        ];
        let expected = [
            (
                "Projects",
                Fate::Keep,
                "Your code. Vitals offers only the build caches and old dependencies inside.",
            ),
            (
                "Documents",
                Fate::Keep,
                "Your own files. Vitals does not touch them.",
            ),
            (
                "Video and photo",
                Fate::Keep,
                "Your own files. Vitals does not touch them.",
            ),
            (
                "Downloads",
                Fate::Check,
                "Downloaded files. See what you still need.",
            ),
            (
                "Docker",
                Fate::Check,
                "Images and containers. The spare space can be compacted, but by hand.",
            ),
            (
                "Programs",
                Fate::Keep,
                "Their settings and profiles. Without them the programs forget you.",
            ),
            (
                "AI models",
                Fate::Check,
                "Downloaded models. Remove the spare ones in their own program.",
            ),
            (
                "Caches and temporary",
                Fate::Check,
                "Copies for speed. Nothing here is safe to delete now.",
            ),
            (
                "Other",
                Fate::Check,
                "Vitals does not know what this is. Take a look yourself.",
            ),
        ];
        for (group, (name, fate, sentence)) in FolderGroup::ALL.into_iter().zip(expected) {
            let word = match fate {
                Fate::Safe => "can be deleted",
                Fate::Check => "check yourself",
                Fate::Keep => "do not touch as a whole",
            };
            let about = about(group, &tiles, &[]);
            assert_eq!(
                (about.name, about.word, about.fate, about.sentence.as_str()),
                (name, word, fate, sentence)
            );
        }
    }

    #[test]
    fn the_map_speaks_russian_too() {
        let map = folder_map(&[npm_cache()], &[b()], Locale::Ru);
        assert_eq!(map[0].name, "Кэши и временное");
        assert_eq!(map[0].word, "можно удалить");
        let about = about_of(FolderGroup::Caches, &[npm_cache()], &[b()], Locale::Ru).unwrap();
        assert_eq!(
            about.sentence,
            "Копии для скорости и остатки закрытых программ. Сейчас Vitals может освободить до 5,0 ГБ: временные \
             файлы — только старше 7 дней, кэши pnpm и npm — частично."
        );
    }

    #[test]
    fn a_tile_carries_a_full_label_and_the_code_of_its_fate() {
        let map = folder_map(&[npm_cache()], &[b()], Locale::En);
        assert_eq!(map[0].label, "Caches and temporary, 9.0 GB, can be deleted");
        assert_eq!(map[0].fate.code(), "safe");
        assert_eq!(Fate::Check.code(), "check");
        assert_eq!(Fate::Keep.code(), "keep");
    }

    #[test]
    fn the_caches_name_what_the_safe_cleanup_would_free() {
        let caches = about(FolderGroup::Caches, &[npm_cache()], &[b()]);
        assert_eq!(caches.word, "can be deleted");
        assert_eq!(caches.fate, Fate::Safe);
        assert_eq!(
            caches.sentence,
            "Copies for speed and leftovers of closed programs. Vitals can free up to 5.0 GB now: temporary files \
             only when older than 7 days, the pnpm and npm caches in part."
        );
    }

    #[test]
    fn a_safe_item_counts_once_whether_it_lies_in_a_folder_of_the_caches_or_around_it() {
        let temp = |label| tile(label, Category::Other, GIB);
        // the item of `a` lies around both folders, the store inside the folder of pnpm
        let tiles = [
            temp(r"AppData\Local\Temp\one"),
            temp(r"AppData\Local\Temp\two"),
            tile(r"AppData\Local\pnpm", Category::PackageCaches, GIB),
        ];
        let store = item(
            CandidateKind::PnpmStore,
            r"c:\users\me\appdata\local\pnpm\store",
            2 * GIB,
        );
        let sentence = about(FolderGroup::Caches, &tiles, &[a(), store]).sentence;
        assert!(sentence.contains("can free 5.0 GB now"), "{sentence}");
    }

    #[test]
    fn caches_without_a_safe_item_are_to_check() {
        let review = Candidate {
            group: Group::Review,
            ..b()
        };
        let tiny = item(
            CandidateKind::NpmCache,
            r"C:\Users\me\AppData\Local\npm-cache",
            MIB / 2,
        );
        // e is safe and needs admin but holds nothing, c and d lie elsewhere
        for items in [vec![], vec![review], vec![tiny], vec![c(), d(), e(), f()]] {
            let caches = about(FolderGroup::Caches, &[npm_cache()], &items);
            assert_eq!(caches.word, "check yourself", "{items:?}");
            assert_eq!(
                caches.sentence,
                "Copies for speed. Nothing here is safe to delete now."
            );
        }
    }

    #[test]
    fn a_folded_tile_does_not_lie_around_every_item() {
        let tiles = [folded(Category::PackageCaches, GIB)];
        let caches = about(FolderGroup::Caches, &tiles, &[a(), b()]);
        assert_eq!(caches.fate, Fate::Check);
    }

    #[test]
    fn a_safe_item_of_a_sibling_with_a_common_prefix_is_not_in_the_folder() {
        let tools = tile(r"AppData\Local\pnpm-tools", Category::PackageCaches, GIB);
        let store = item(
            CandidateKind::PnpmStore,
            r"C:\Users\me\AppData\Local\pnpm",
            GIB,
        );
        let caches = about(FolderGroup::Caches, &[tools], &[store]);
        assert_eq!(caches.fate, Fate::Check);
    }

    #[test]
    fn projects_with_a_safe_cache_inside_stay_untouched() {
        let tiles = [tile(r"Code\app", Category::CodeProjects, 9 * GIB)];
        let next = item(
            CandidateKind::NextCache,
            r"C:\Users\me\Code\app\.next\cache",
            2 * GIB,
        );
        let projects = about(FolderGroup::Projects, &tiles, &[next]);
        assert_eq!(projects.word, "do not touch as a whole");
        assert_eq!(projects.fate, Fate::Keep);
        assert!(projects.sentence.starts_with("Your code."));
    }

    #[test]
    fn a_tiny_group_is_still_big_enough_to_press() {
        let tiles = [
            tile("Documents", Category::DocumentsMedia, 999 * MIB),
            tile("Games", Category::Other, MIB),
        ];
        let map = folder_map(&tiles, &[], Locale::En);
        let other = map
            .iter()
            .find(|tile| tile.group == FolderGroup::Other)
            .unwrap();
        // the whole map is 100 x 100 percent
        assert!(other.position.width * other.position.height >= 0.019 * 10_000.0);
        assert_eq!(other.size, "1.0 MB");
    }

    #[test]
    fn the_positions_are_percents_of_the_map_in_the_share_of_the_sizes() {
        let tiles = [
            tile("Documents", Category::DocumentsMedia, 3 * GIB),
            tile("Games", Category::Other, GIB),
        ];
        let map = folder_map(&tiles, &[], Locale::En);
        let area = |index: usize| map[index].position.width * map[index].position.height;
        assert!((area(0) - 7500.0).abs() < 1e-6);
        assert!((area(1) - 2500.0).abs() < 1e-6);
        for tile in &map {
            let Rect {
                x,
                y,
                width,
                height,
            } = tile.position;
            assert!(x >= 0.0 && y >= 0.0);
            assert!(x + width <= 100.0 + 1e-6 && y + height <= 100.0 + 1e-6);
        }
    }

    #[test]
    fn the_folders_of_a_group_are_its_three_biggest_without_the_rests() {
        let tiles = [
            tile(r"Downloads\b", Category::Other, 2 * GIB),
            rest_of("Downloads", Category::Other, 50 * GIB),
            tile(r"Downloads\d", Category::Other, GIB),
            tile(r"Downloads\a", Category::Other, 4 * GIB),
            tile(r"Downloads\c", Category::Other, 3 * GIB),
        ];
        let folders = about(FolderGroup::Downloads, &tiles, &[]).folders;
        let names: Vec<&str> = folders.iter().map(|folder| folder.name.as_str()).collect();
        assert_eq!(names, [r"Downloads\a", r"Downloads\c", r"Downloads\b"]);
        assert_eq!(folders[0].path, r"C:\Users\me\Downloads\a");
        assert_eq!(folders[0].size, "4.0 GB");
        let only_rest = [folded(Category::Other, GIB)];
        assert_eq!(
            about(FolderGroup::Other, &only_rest, &[]).folders,
            Vec::new()
        );
    }

    #[test]
    fn the_caches_are_chosen_first_and_without_them_the_biggest_group() {
        let mut tiles = vec![
            tile(r"Desktop\Code", Category::CodeProjects, 5 * GIB),
            tile(r"Downloads\a", Category::Other, 3 * GIB),
            tile(r"Downloads\b", Category::Other, 3 * GIB),
        ];
        assert_eq!(first_choice(&tiles), Some(FolderGroup::Downloads));
        tiles.push(folded(Category::PackageCaches, MIB));
        assert_eq!(first_choice(&tiles), Some(FolderGroup::Caches));
    }

    #[test]
    fn no_tile_gives_an_empty_map() {
        assert_eq!(folder_map(&[], &[a()], Locale::En), Vec::new());
        assert_eq!(first_choice(&[]), None);
        assert_eq!(about_of(FolderGroup::Caches, &[], &[a()], Locale::En), None);
    }
}
