//! The treemap of the home: the tiles with their fills and labels, and the legend.

use vitals_ipc::{Candidate, Category, Group, Tile};

use super::squarify::{Rect, squarify};
use crate::format;
use crate::i18n::Locale;

pub const TREEMAP_WIDTH: f64 = 1000.0;
pub const TREEMAP_HEIGHT: f64 = 520.0;
const LABEL_MIN_WIDTH: f64 = 110.0;
const LABEL_MIN_HEIGHT: f64 = 44.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TreemapMode {
    #[default]
    Category,
    Cleanup,
}

/// The fill of a tile: its category, or what cleaning it could do
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileFill {
    Category(Category),
    Safe,
    Review,
    Nothing,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TreemapTile {
    pub key: String,
    pub rect: Rect,
    pub fill: TileFill,
    pub title: String,
    pub label: Option<String>,
    pub size: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegendEntry {
    pub fill: TileFill,
    pub label: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Treemap {
    pub tiles: Vec<TreemapTile>,
    pub legend: Vec<LegendEntry>,
}

pub(super) fn is_inside(path: &str, folder: &str) -> bool {
    let child = path.to_lowercase();
    let parent = folder.to_lowercase();
    child == parent || child.starts_with(&format!("{parent}\\"))
}

/// A tile is "safe" when a whitelisted candidate lies inside it (or holds it), "review" for a review-only one.
pub fn cleanup_status(tile: &Tile, candidates: &[Candidate]) -> TileFill {
    if tile.is_rest {
        return TileFill::Nothing;
    }
    let tile_path = tile.path.to_string_lossy();
    let related: Vec<&Candidate> = candidates
        .iter()
        .filter(|candidate| candidate.bytes > 0)
        .filter(|candidate| {
            candidate.path.as_ref().is_some_and(|path| {
                let path = path.to_string_lossy();
                is_inside(&path, &tile_path) || is_inside(&tile_path, &path)
            })
        })
        .collect();
    if related
        .iter()
        .any(|candidate| candidate.group == Group::Safe)
    {
        TileFill::Safe
    } else if related.is_empty() {
        TileFill::Nothing
    } else {
        TileFill::Review
    }
}

pub fn treemap(
    tiles: &[Tile],
    candidates: &[Candidate],
    mode: TreemapMode,
    locale: Locale,
) -> Treemap {
    let texts = &locale.texts().disks;
    let categories = &locale.texts().disk;
    let sizes: Vec<u64> = tiles.iter().map(|tile| tile.bytes).collect();
    let bounds = Rect {
        x: 0.0,
        y: 0.0,
        width: TREEMAP_WIDTH,
        height: TREEMAP_HEIGHT,
    };
    let placed = squarify(&sizes, bounds);

    let tiles = placed
        .into_iter()
        .filter_map(|(index, rect)| tiles.get(index).map(|tile| (tile, rect)))
        .map(|(tile, rect)| {
            let size = format::bytes(tile.bytes, locale);
            let category = categories.category(tile.category);
            let name = if tile.is_rest {
                let base = if tile.label.is_empty() {
                    category
                } else {
                    &tile.label
                };
                format!("{base} · {}", texts.rest)
            } else {
                tile.label.clone()
            };
            // The tile shows the folder name; the hover title carries the whole path from the home
            let label = if tile.is_rest {
                name.clone()
            } else {
                name.rsplit('\\').next().unwrap_or(&name).to_owned()
            };
            let is_labelled = rect.width >= LABEL_MIN_WIDTH && rect.height >= LABEL_MIN_HEIGHT;
            TreemapTile {
                key: format!(
                    "{}|{}|{:?}|{}",
                    tile.path.display(),
                    tile.label,
                    tile.category,
                    tile.is_rest
                ),
                rect,
                fill: match mode {
                    TreemapMode::Category => TileFill::Category(tile.category),
                    TreemapMode::Cleanup => cleanup_status(tile, candidates),
                },
                title: format!("{name} — {size} — {category}"),
                label: is_labelled.then_some(label),
                size,
            }
        })
        .collect();

    let legend = match mode {
        TreemapMode::Category => Category::ALL
            .into_iter()
            .map(|category| LegendEntry {
                fill: TileFill::Category(category),
                label: categories.category(category),
            })
            .collect(),
        TreemapMode::Cleanup => vec![
            LegendEntry {
                fill: TileFill::Safe,
                label: texts.tile_safe,
            },
            LegendEntry {
                fill: TileFill::Review,
                label: texts.tile_review,
            },
            LegendEntry {
                fill: TileFill::Nothing,
                label: texts.tile_none,
            },
        ],
    };
    Treemap { tiles, legend }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::views::disks::tests::candidate;

    fn tile(path: &str, bytes: u64, category: Category) -> Tile {
        Tile {
            path: PathBuf::from(path),
            label: path.trim_start_matches(r"C:\Users\someone\").to_owned(),
            bytes,
            category,
            is_rest: false,
        }
    }

    #[test]
    fn marks_a_tile_by_the_strongest_candidate_inside_it_or_around_it() {
        let candidates = [
            candidate(
                r"C:\Users\someone\AppData\Local\pnpm\store",
                Group::Safe,
                10,
            ),
            candidate(
                r"C:\Users\someone\Desktop\Code\old\node_modules",
                Group::Review,
                10,
            ),
        ];
        let pnpm = tile(
            r"C:\Users\someone\AppData\Local\pnpm",
            100,
            Category::PackageCaches,
        );
        let project = tile(
            r"C:\Users\someone\Desktop\Code\old",
            100,
            Category::CodeProjects,
        );
        let documents = tile(r"C:\Users\someone\Documents", 10, Category::DocumentsMedia);
        assert_eq!(cleanup_status(&pnpm, &candidates), TileFill::Safe);
        assert_eq!(cleanup_status(&project, &candidates), TileFill::Review);
        assert_eq!(cleanup_status(&documents, &candidates), TileFill::Nothing);
    }

    #[test]
    fn does_not_take_a_sibling_with_a_common_prefix_for_a_parent() {
        let tools = tile(
            r"C:\Users\someone\AppData\Local\pnpm-tools",
            10,
            Category::DevTools,
        );
        let candidates = [candidate(
            r"C:\Users\someone\AppData\Local\pnpm",
            Group::Safe,
            10,
        )];
        assert_eq!(cleanup_status(&tools, &candidates), TileFill::Nothing);
    }

    #[test]
    fn ignores_an_empty_candidate() {
        let pnpm = tile(
            r"C:\Users\someone\AppData\Local\pnpm",
            100,
            Category::PackageCaches,
        );
        let candidates = [candidate(
            r"C:\Users\someone\AppData\Local\pnpm",
            Group::Safe,
            0,
        )];
        assert_eq!(cleanup_status(&pnpm, &candidates), TileFill::Nothing);
    }

    #[test]
    fn labels_a_big_tile_with_its_folder_name_and_keeps_the_path_in_the_title() {
        let tiles = [
            tile(
                r"C:\Users\someone\AppData\Local\pnpm",
                1000,
                Category::PackageCaches,
            ),
            tile(r"C:\Users\someone\Tiny", 1, Category::Other),
        ];
        let map = treemap(&tiles, &[], TreemapMode::Category, Locale::En);
        let big = &map.tiles[0];
        assert_eq!(big.label.as_deref(), Some("pnpm"));
        assert!(big.title.contains(r"AppData\Local\pnpm"));
        assert_eq!(map.tiles[1].label, None);
        assert_eq!(map.legend.len(), 8);
    }
}
