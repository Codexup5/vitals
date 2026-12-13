//! The overview screen: the first screen of the window, one tile per module. One command answers for all of them, a
//! part each, so a failed part holds back only its tile. The screen reads again on open and on Retry; nothing polls.
//!
//! The tiles are keyed and each one reads its own memo, so a refetch redraws the words of one tile and the links keep
//! the focus.

use leptos::prelude::*;
use leptos_router::components::A;
use vitals_ipc::{Overview, command};

use super::icons::{Glyph, Icon, icon_of};
use super::widgets::{Empty, Failure, Skeleton, SkeletonKind, Tag};
use crate::ipc::{self, IpcError};
use crate::modules::Module;
use crate::preferences::PreferencesStore;
use crate::views::overview::{OverviewView, TileView, screen_of};

/// What the overview shows as a whole; the tiles stand apart from it
#[derive(Debug, Clone, PartialEq, Eq)]
enum Phase {
    Loading,
    Error(&'static str),
    Partial(String),
    Ready,
}

/// The tile of a module in a screen, if the screen has one
fn tile_of(screen: &OverviewView, module: Module) -> Option<TileView> {
    match screen {
        OverviewView::Ready(tiles) | OverviewView::Partial { tiles, .. } => tiles
            .iter()
            .find(|card| card.module == module)
            .map(|card| card.view.clone()),
        OverviewView::Loading | OverviewView::Error(_) => None,
    }
}

#[component]
pub fn OverviewPage() -> impl IntoView {
    let store = PreferencesStore::get();
    let locale = move || store.locale();
    let overview: LocalResource<Result<Overview, IpcError>> =
        LocalResource::new(|| async { ipc::call(command::OVERVIEW, &()).await });
    let retry = move || overview.refetch();

    let screen = Memo::new(move |_| {
        let locale = locale();
        let answer = overview.get();
        screen_of(
            answer
                .as_ref()
                .map(|answer| answer.as_ref().map_err(|error| error.text(locale))),
            locale,
        )
    });
    let phase = Memo::new(move |_| match screen.get() {
        OverviewView::Loading => Phase::Loading,
        OverviewView::Error(message) => Phase::Error(message),
        OverviewView::Partial { message, .. } => Phase::Partial(message),
        OverviewView::Ready(_) => Phase::Ready,
    });
    let shown = Memo::new(move |_| match screen.get() {
        OverviewView::Ready(tiles) | OverviewView::Partial { tiles, .. } => {
            tiles.iter().map(|card| card.module).collect()
        }
        OverviewView::Loading | OverviewView::Error(_) => Vec::new(),
    });

    view! {
        <main class="page">
            <header class="page-heading">
                <h1>{move || locale().texts().overview.title}</h1>
            </header>
            {move || match phase.get() {
                Phase::Loading => {
                    view! { <Skeleton kind=SkeletonKind::Tiles(Module::ALL.len()) /> }.into_any()
                }
                Phase::Error(message) => {
                    view! { <Failure message retry=locale().texts().common.retry on_retry=retry /> }
                        .into_any()
                }
                Phase::Partial(message) => {
                    view! { <PartialBanner message retry /> }.into_any()
                }
                Phase::Ready => ().into_any(),
            }}
            <Show when=move || matches!(phase.get(), Phase::Partial(_) | Phase::Ready)>
                <ul class="tiles">
                    <For each=move || shown.get() key=|module| module.id() let(module)>
                        <li>
                            <Tile module screen />
                        </li>
                    </For>
                </ul>
            </Show>
        </main>
    }
}

/// The banner over the tiles that stand when some did not answer: how many, and one retry for all
#[component]
fn PartialBanner(message: String, retry: impl Fn() + 'static) -> impl IntoView {
    let store = PreferencesStore::get();
    view! {
        <div role="alert" class="banner">
            <Glyph icon=Icon::Alert />
            <p>{message}</p>
            <button type="button" on:click=move |_| retry()>
                {move || store.locale().texts().common.retry}
            </button>
        </div>
    }
}

/// A module as a link to its section: its glyph, title, reading, hint and the pill of its tone
#[component]
fn Tile(module: Module, screen: Memo<OverviewView>) -> impl IntoView {
    let store = PreferencesStore::get();
    let tile = Memo::new(move |_| tile_of(&screen.get(), module));
    let icon = icon_of(module.section());
    view! {
        <A href=module.section().path() attr:class="tile">
            {move || {
                let locale = store.locale();
                let texts = locale.texts();
                let body = match tile.get() {
                    None | Some(TileView::Loading) => {
                        view! { <span class="tile-placeholder" aria-busy="true"></span> }.into_any()
                    }
                    Some(TileView::Error(message)) => {
                        view! { <span class="tile-note">{message}</span> }.into_any()
                    }
                    Some(TileView::Empty) => {
                        view! { <Empty text=texts.common.missing icon /> }.into_any()
                    }
                    Some(TileView::Ready(ready)) => {
                        view! {
                            <span class="tile-reading">{ready.reading}</span>
                            <span class="muted">{ready.hint}</span>
                            {ready
                                .tone
                                .map(|(tone, word)| view! { <Tag tone>{word}</Tag> })}
                        }
                        .into_any()
                    }
                };
                view! {
                    <span class="tile-head">
                        <Glyph icon />
                        <span class="tile-title">{module.title(locale)}</span>
                    </span>
                    {body}
                }
            }}
        </A>
    }
}
