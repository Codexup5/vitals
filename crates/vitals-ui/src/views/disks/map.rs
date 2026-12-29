//! The folder map of the Disks page as data: the tiles of the scan made into nine groups, each with a word that says
//! what to do with it.

use vitals_ipc::{Candidate, Category, Group, Tile};

use super::lists::{is_bound, is_shown, size_label};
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
            is_upper_bound: sum.is_upper_bound || is_bound(item),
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
        (texts.caches_can_free)(&size_label(freeable.bytes, freeable.is_upper_bound, locale))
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
mod about_tests;
#[cfg(test)]
mod tile_tests;
