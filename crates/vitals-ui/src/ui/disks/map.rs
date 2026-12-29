//! The folder map of the Disks page: the three keys, a tile for each group of folders, and what is said of the pressed
//! one, with its biggest folders.

use leptos::prelude::*;

use super::scan_of;
use crate::i18n::Locale;
use crate::texts::DisksPage;
use crate::views::disks::Shown;
use crate::views::disks::map::{
    Fate, FolderGroup, GroupAbout, GroupFolder, MapTile, about_of, first_choice, folder_map,
};

/// The map over the tiles of the last scan. A press changes only which tile is pressed and what is said below, so the
/// tiles keep their elements and the focus.
#[component]
pub fn FolderMap(
    shown: Memo<Shown>,
    /// The group the user pressed; none until a press
    picked: RwSignal<Option<FolderGroup>>,
    reveal_failed: RwSignal<bool>,
    on_reveal: Callback<String>,
    locale: Signal<Locale>,
) -> impl IntoView {
    let tiles = Memo::new(move |_| {
        let locale = locale.get();
        shown.with(|shown| {
            scan_of(shown).map_or_else(Vec::new, |scan| {
                folder_map(&scan.tiles, &scan.candidates, locale)
            })
        })
    });
    // A new scan may have no folder of the pressed group: then the first choice holds again
    let chosen = Memo::new(move |_| {
        picked
            .get()
            .filter(|group| tiles.with(|tiles| tiles.iter().any(|tile| tile.group == *group)))
            .or_else(|| shown.with(|shown| first_choice(&scan_of(shown)?.tiles)))
    });
    let about = Memo::new(move |_| {
        let locale = locale.get();
        let group = chosen.get()?;
        shown.with(|shown| {
            let scan = scan_of(shown)?;
            about_of(group, &scan.tiles, &scan.candidates, locale)
        })
    });
    let texts = move || &locale.get().texts().disks;

    view! {
        <section class="card disks-map" aria-labelledby="disks-map-title">
            <header>
                <h2 id="disks-map-title">{move || texts().map_title}</h2>
                {move || view! { <Keys texts=texts() /> }}
            </header>
            <p class="muted">{move || texts().map_hint}</p>
            <div class="disks-tiles">
                {move || {
                    tiles
                        .get()
                        .into_iter()
                        .map(|tile| view! { <GroupTile tile chosen picked /> })
                        .collect_view()
                }}
            </div>
            {move || about.get().map(|about| view! { <About about on_reveal texts=texts() /> })}
            {move || {
                reveal_failed
                    .get()
                    .then(|| {
                        view! {
                            <p role="alert" class="muted">
                                {texts().reveal_failed}
                            </p>
                        }
                    })
            }}
        </section>
    }
}

/// The three words of the map beside their colours
#[component]
fn Keys(texts: &'static DisksPage) -> impl IntoView {
    view! {
        <ul class="disks-keys">
            {[
                (Fate::Safe, texts.fate_safe),
                (Fate::Check, texts.fate_check),
                (Fate::Keep, texts.fate_keep),
            ]
                .into_iter()
                .map(|(fate, word)| {
                    view! {
                        <li data-fate=fate.code()>
                            <i aria-hidden="true"></i>
                            {word}
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}

/// A group as a button placed by its share: the position is set as properties, the CSP refuses a `style` attribute
#[component]
fn GroupTile(
    tile: MapTile,
    chosen: Memo<Option<FolderGroup>>,
    picked: RwSignal<Option<FolderGroup>>,
) -> impl IntoView {
    let group = tile.group;
    let position = tile.position;
    view! {
        <button
            type="button"
            class="disks-tile"
            data-fate=tile.fate.code()
            aria-pressed=move || (chosen.get() == Some(group)).to_string()
            aria-label=tile.label
            style:left=format!("{:.3}%", position.x)
            style:top=format!("{:.3}%", position.y)
            style:width=format!("{:.3}%", position.width)
            style:height=format!("{:.3}%", position.height)
            on:click=move |_| picked.set(Some(group))
        >
            <span>
                <b>{tile.name}</b>
                <i>{tile.size}</i>
            </span>
        </button>
    }
}

/// The word and the sentence of the pressed group, with its biggest folders
#[component]
fn About(
    about: GroupAbout,
    on_reveal: Callback<String>,
    texts: &'static DisksPage,
) -> impl IntoView {
    view! {
        <div class="disks-about">
            <p class="disks-line">
                <b>{about.name}</b>
                <span class="tag" data-fate=about.fate.code()>
                    {about.word}
                </span>
            </p>
            <p>{about.sentence}</p>
            {(!about.folders.is_empty())
                .then(|| {
                    view! {
                        <h3 class="muted">{texts.biggest_folders}</h3>
                        <ul>
                            {about
                                .folders
                                .into_iter()
                                .enumerate()
                                .map(|(index, folder)| {
                                    view! { <Folder folder index on_reveal texts /> }
                                })
                                .collect_view()}
                        </ul>
                    }
                })}
        </div>
    }
}

/// A folder with its size and the way to Explorer; the button is described by the name of its folder
#[component]
fn Folder(
    folder: GroupFolder,
    index: usize,
    on_reveal: Callback<String>,
    texts: &'static DisksPage,
) -> impl IntoView {
    let id = format!("disks-folder-{index}");
    let path = folder.path;
    view! {
        <li>
            <span class="disks-folder" id=id.clone()>
                {folder.name}
            </span>
            <span class="mono nowrap">{folder.size}</span>
            <button type="button" aria-describedby=id on:click=move |_| on_reveal.run(path.clone())>
                {texts.reveal}
            </button>
        </li>
    }
}
