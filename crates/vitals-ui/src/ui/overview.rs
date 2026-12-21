//! The overview screen: the first screen of the window. The verdict, the sections that need attention, then the calm
//! ones, a tile each. One command answers for all of them, a part each, so a failed part holds back only its tile. The
//! screen reads on open, on Refresh and on Retry; nothing polls.
//!
//! The tiles are keyed and each one reads its own memo, so a refetch redraws the words of one tile and a link keeps
//! the focus while its tile stays in its grid.

use leptos::prelude::*;
use leptos_router::components::A;
use vitals_ipc::{Overview, command};

use super::icons::{Glyph, Icon, icon_of};
use super::widgets::{Empty, Failure, Skeleton, SkeletonKind, Tag};
use crate::ipc::{self, IpcError};
use crate::modules::Module;
use crate::preferences::PreferencesStore;
use crate::views::disks::Tone;
use crate::views::overview::{
    Board, OverviewView, TileCard, TileView, Verdict, screen_of, tone_word, verdict_text,
    verdict_tone,
};

/// What the overview shows as a whole; the tiles stand apart from it
#[derive(Debug, Clone, PartialEq, Eq)]
enum Phase {
    Loading,
    Error(&'static str),
    Ready,
}

/// What one grid of the board holds, in its order
fn modules_of(screen: &OverviewView, grid: fn(&Board) -> &[TileCard]) -> Vec<Module> {
    match screen {
        OverviewView::Ready(board) => grid(board).iter().map(|card| card.module).collect(),
        OverviewView::Loading | OverviewView::Error(_) => Vec::new(),
    }
}

/// The tile of a module in a screen, if the screen has one
fn tile_of(screen: &OverviewView, module: Module) -> Option<TileView> {
    match screen {
        OverviewView::Ready(board) => board
            .attention
            .iter()
            .chain(&board.calm)
            .find(|card| card.module == module)
            .map(|card| card.view.clone()),
        OverviewView::Loading | OverviewView::Error(_) => None,
    }
}

#[component]
pub fn OverviewPage() -> impl IntoView {
    let store = PreferencesStore::get();
    let locale = move || store.locale();
    let is_reading = RwSignal::new(false);
    let overview: LocalResource<Result<Overview, IpcError>> =
        LocalResource::new(move || async move {
            is_reading.set(true);
            let answer = ipc::call(command::OVERVIEW, &()).await;
            // The page may be closed by now, and its signal with it
            is_reading.try_set(false);
            answer
        });
    // One call at a time: a press while it runs asks for nothing new
    let refresh = move || {
        if !is_reading.get_untracked() {
            overview.refetch();
        }
    };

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
        OverviewView::Ready(_) => Phase::Ready,
    });
    let banner = Memo::new(move |_| match screen.get() {
        OverviewView::Ready(board) => board.banner,
        OverviewView::Loading | OverviewView::Error(_) => None,
    });
    let verdict = Memo::new(move |_| match screen.get() {
        OverviewView::Ready(board) => Some((board.verdict, verdict_tone(&board))),
        OverviewView::Loading | OverviewView::Error(_) => None,
    });
    let attention = Memo::new(move |_| modules_of(&screen.get(), |board| &board.attention));
    let calm = Memo::new(move |_| modules_of(&screen.get(), |board| &board.calm));
    let has_attention = Memo::new(move |_| !attention.get().is_empty());

    view! {
        <main class="page">
            <header class="page-header">
                <div class="page-heading">
                    <h1>{move || locale().texts().overview.title}</h1>
                    <div class="scan">
                        <button
                            type="button"
                            disabled=move || is_reading.get()
                            aria-busy=move || is_reading.get().to_string()
                            on:click=move |_| refresh()
                        >
                            {move || locale().texts().overview.refresh}
                        </button>
                    </div>
                </div>
            </header>
            {move || match phase.get() {
                Phase::Loading => {
                    view! { <Skeleton kind=SkeletonKind::Tiles(Module::ALL.len()) /> }.into_any()
                }
                Phase::Error(message) => {
                    view! { <Failure message retry=locale().texts().common.retry on_retry=refresh /> }
                        .into_any()
                }
                Phase::Ready => ().into_any(),
            }}
            {move || banner.get().map(|message| view! { <PartialBanner message retry=refresh /> })}
            <div role="status">
                {move || {
                    verdict.get().map(|(verdict, tone)| view! { <VerdictLine verdict tone /> })
                }}
            </div>
            <Show when=move || has_attention.get()>
                <section class="section">
                    <h2>{move || locale().texts().overview.attention_title}</h2>
                    <Tiles modules=attention screen />
                </section>
            </Show>
            <Show when=move || !calm.get().is_empty()>
                <section class="section">
                    <Show when=move || has_attention.get()>
                        <h2>{move || locale().texts().overview.calm_title}</h2>
                    </Show>
                    <Tiles modules=calm screen />
                </section>
            </Show>
        </main>
    }
}

/// The verdict in words, with a glyph in its tone; the pill says how bad an attention is, never the colour alone
#[component]
fn VerdictLine(verdict: Verdict, tone: Option<Tone>) -> impl IntoView {
    let store = PreferencesStore::get();
    let icon = match verdict {
        Verdict::AllOk => Icon::Check,
        Verdict::Attention(_) | Verdict::Partial => Icon::Alert,
    };
    view! {
        <p class="verdict" data-tone=tone.map(Tone::code)>
            <Glyph icon />
            <span>{move || verdict_text(verdict, store.locale())}</span>
            {tone
                .filter(|_| matches!(verdict, Verdict::Attention(_)))
                .map(|tone| view! { <Tag tone>{move || tone_word(tone, store.locale())}</Tag> })}
        </p>
    }
}

/// A grid of tiles, one per module
#[component]
fn Tiles(modules: Memo<Vec<Module>>, screen: Memo<OverviewView>) -> impl IntoView {
    view! {
        <ul class="tiles">
            <For each=move || modules.get() key=|module| module.id() let(module)>
                <li>
                    <Tile module screen />
                </li>
            </For>
        </ul>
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
                    None => {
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
