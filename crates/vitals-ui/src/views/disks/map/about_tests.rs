//! What is said of a group: its sentence, what can be freed in it, its folders, which one is chosen first.

use vitals_ipc::{CandidateKind, Group};

use super::tile_tests::{about, folded, item, npm_cache, rest_of, tile};
use super::*;
use crate::views::disks::ticks::tests::{GIB, MIB, a, b, c, d, e, f};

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
