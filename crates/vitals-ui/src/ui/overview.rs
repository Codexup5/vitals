//! The overview screen: the first screen of the window. The verdict with what takes the system drive, what to do beside
//! the rest of the system, then four readings. One command answers for all of it, a part each, so a failed part holds
//! back only its block. The screen reads on open, on Retry and on "Check again"; nothing polls.
//!
//! Each block reads its own memo, so a refetch redraws only what changed and a link keeps the focus.

use leptos::prelude::*;
use leptos_router::components::A;
use vitals_ipc::Section;

use super::chart::DotsFigure;
use super::icons::{Glyph, Icon, icon_of};
use super::widgets::{Empty, Failure};
use crate::modules::Module;
use crate::overview_store::OverviewStore;
use crate::preferences::PreferencesStore;
use crate::views::advice::{Action, Mood, Todo};
use crate::views::disks::Tone;
use crate::views::overview::{Fact, OverviewView, Page, Strip, screen_of};
use crate::views::readings::{Reading, ReadingView};
use crate::views::usage::{BAR_WIDTH, UsageView};

/// The height of the drawing of the disk bar
const BAR_HEIGHT: u32 = 28;

/// What the page shows as a whole; the blocks of a ready one stand apart from it
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Loading,
    Error(&'static str),
    FirstStart(&'static str),
    Ready,
}

/// A block of the ready page as its own memo
fn block<T>(
    screen: Memo<OverviewView>,
    read: impl Fn(&Page) -> T + Send + Sync + 'static,
) -> Memo<Option<T>>
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    Memo::new(move |_| {
        screen.with(|view| match view {
            OverviewView::Ready(page) => Some(read(page)),
            OverviewView::Loading | OverviewView::Error(_) | OverviewView::FirstStart { .. } => {
                None
            }
        })
    })
}

#[component]
pub fn OverviewPage() -> impl IntoView {
    let store = PreferencesStore::get();
    let overview = OverviewStore::get();
    overview.ask();
    let refresh = move || overview.ask();

    let screen = Memo::new(move |_| {
        let locale = store.locale();
        overview.with(|state| screen_of(state.shown(locale), state.stale_error(locale), locale))
    });
    let phase = Memo::new(move |_| {
        screen.with(|view| match view {
            OverviewView::Loading => Phase::Loading,
            OverviewView::Error(message) => Phase::Error(message),
            OverviewView::FirstStart { sentence, .. } => Phase::FirstStart(sentence),
            OverviewView::Ready(_) => Phase::Ready,
        })
    });
    let stale = Memo::new(move |_| {
        screen.with(|view| match view {
            OverviewView::FirstStart { stale, .. } => *stale,
            OverviewView::Ready(page) => page.stale,
            OverviewView::Loading | OverviewView::Error(_) => None,
        })
    });
    let failed = block(screen, |page| page.failed.clone());
    let retry = move || store.locale().texts().common.retry;

    view! {
        <main class="page overview">
            {move || {
                stale
                    .get()
                    .map(|message| view! { <Failure message retry=retry() on_retry=refresh /> })
            }}
            {move || {
                failed.get().flatten().map(|message| view! { <PartialBanner message retry=refresh /> })
            }}
            {move || match phase.get() {
                Phase::Loading => view! { <HiddenTitle /> <Bones /> }.into_any(),
                Phase::Error(message) => {
                    view! {
                        <HiddenTitle />
                        <Failure message retry=retry() on_retry=refresh />
                    }
                        .into_any()
                }
                Phase::FirstStart(sentence) => view! { <FirstStart sentence /> }.into_any(),
                Phase::Ready => {
                    view! {
                        <VerdictBlock screen />
                        <div class="overview-columns">
                            <TodoBlock screen />
                            <RestBlock screen />
                        </div>
                        <Readings screen />
                    }
                        .into_any()
                }
            }}
        </main>
    }
}

/// The heading of the states that show none: a screen reader still finds the page by it
#[component]
fn HiddenTitle() -> impl IntoView {
    let store = PreferencesStore::get();
    view! { <h1 class="visually-hidden">{move || store.locale().texts().app.overview}</h1> }
}

/// The banner over the blocks that stand when some parts did not answer: how many, and one retry for all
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

/// Still blocks in the shape of the page while the first answer is read
#[component]
fn Bones() -> impl IntoView {
    let store = PreferencesStore::get();
    view! {
        <div class="overview-bones" aria-busy="true">
            <p>{move || store.locale().texts().overview.reading}</p>
            <div class="bone bone-verdict"></div>
            <div class="overview-columns">
                <div class="bone"></div>
                <div class="bone"></div>
            </div>
            <div class="overview-readings">
                {(0..4).map(|_| view! { <div class="bone"></div> }).collect_view()}
            </div>
        </div>
    }
}

/// The page before the first readings: there is nothing to judge yet
#[component]
fn FirstStart(sentence: &'static str) -> impl IntoView {
    let store = PreferencesStore::get();
    let overview = OverviewStore::get();
    view! {
        <section class="overview-blank">
            <h1>{move || store.locale().texts().overview.first_title}</h1>
            <p>{sentence}</p>
            <button type="button" class="primary" on:click=move |_| overview.ask()>
                {move || store.locale().texts().menu.check_again}
            </button>
        </section>
    }
}

const fn mood_code(mood: Mood) -> &'static str {
    match mood {
        Mood::Alarm => "alarm",
        Mood::Calm => "calm",
        Mood::Neutral => "neutral",
    }
}

/// The verdict in words with its button, and what takes the system drive beside it
#[component]
fn VerdictBlock(screen: Memo<OverviewView>) -> impl IntoView {
    let verdict = block(screen, |page| page.verdict.clone());
    let usage = block(screen, |page| page.usage.clone());
    let action =
        Memo::new(move |_| verdict.with(|shown| shown.as_ref().map(|verdict| verdict.action)));

    view! {
        <section
            class="verdict"
            data-mood=move || {
                verdict.with(|shown| shown.as_ref().map(|verdict| mood_code(verdict.mood)))
            }
        >
            <div class="verdict-told">
                <div role="status">
                    {move || {
                        verdict
                            .get()
                            .map(|verdict| {
                                view! {
                                    {verdict
                                        .eyebrow
                                        .map(|eyebrow| {
                                            view! { <p class="verdict-eyebrow">{eyebrow}</p> }
                                        })}
                                    <h1>{verdict.headline}</h1>
                                    <p class="verdict-sentence">{verdict.sentence}</p>
                                }
                            })
                    }}
                </div>
                <div class="verdict-actions">
                    {move || action.get().map(|action| view! { <VerdictButton action /> })}
                    {move || {
                        verdict
                            .with(|shown| shown.as_ref().and_then(|verdict| verdict.gain.clone()))
                            .map(|gain| view! { <span>{gain}</span> })
                    }}
                </div>
            </div>
            {move || {
                usage
                    .get()
                    .and_then(Result::transpose)
                    .map(|usage| view! { <UsagePanel usage /> })
            }}
        </section>
    }
}

/// A link to the section of the cause, or the button that reads the overview again
#[component]
fn VerdictButton(action: Action) -> impl IntoView {
    let overview = OverviewStore::get();
    match action.section {
        Some(section) => view! {
            <A href=section.path() attr:class="verdict-action">
                {action.label}
            </A>
        }
        .into_any(),
        None => view! {
            <button
                type="button"
                class="verdict-action"
                aria-busy=move || overview.with(|state| state.is_reading).to_string()
                on:click=move |_| overview.ask()
            >
                {action.label}
            </button>
        }
        .into_any(),
    }
}

/// The dark panel of the verdict: the bar of the system drive and its legend, or why there is none
#[component]
fn UsagePanel(usage: Result<UsageView, &'static str>) -> impl IntoView {
    let store = PreferencesStore::get();
    let usage = match usage {
        Ok(usage) => usage,
        Err(message) => {
            return view! {
                <div class="usage">
                    <h2>{move || Module::Disks.title(store.locale())}</h2>
                    <p>{message}</p>
                </div>
            }
            .into_any();
        }
    };
    view! {
        <figure class="usage">
            <figcaption>{usage.title}</figcaption>
            <svg
                class="usage-bar"
                viewBox=format!("0 0 {BAR_WIDTH} {BAR_HEIGHT}")
                preserveAspectRatio="none"
                role="img"
                aria-label=usage.label
            >
                {usage
                    .bar
                    .into_iter()
                    .map(|part| {
                        view! {
                            <rect
                                data-share=part.share.code()
                                x=part.x
                                width=part.width
                                height=BAR_HEIGHT
                            />
                        }
                    })
                    .collect_view()}
            </svg>
            <ul>
                {usage
                    .legend
                    .into_iter()
                    .map(|row| {
                        view! {
                            <li>
                                <i data-share=row.share.code() aria-hidden="true"></i>
                                <span>{row.word}</span>
                                <b>{row.value}</b>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
            {usage.scanned.map(|scanned| view! { <p>{scanned}</p> })}
            {usage
                .hint
                .map(|hint| {
                    view! {
                        <p>
                            {hint} " "
                            <A href=Section::Disks.path()>
                                {move || store.locale().texts().advice.open_disks}
                            </A>
                        </p>
                    }
                })}
        </figure>
    }
    .into_any()
}

/// What to do, a row each with the link to its section
#[component]
fn TodoBlock(screen: Memo<OverviewView>) -> impl IntoView {
    let store = PreferencesStore::get();
    let todo = block(screen, |page| (page.todo_title, page.todo.clone()));
    view! {
        <section class="overview-todo">
            {move || {
                todo.get()
                    .map(|(title, rows)| {
                        let list = if rows.is_empty() {
                            let text = store.locale().texts().overview.todo_empty;
                            view! { <Empty text icon=Icon::Check /> }.into_any()
                        } else {
                            view! { <ol>{rows.into_iter().map(todo_row).collect_view()}</ol> }
                                .into_any()
                        };
                        view! {
                            <h2>{title}</h2>
                            {list}
                        }
                    })
            }}
        </section>
    }
}

fn todo_row(row: Todo) -> impl IntoView {
    // The buttons of several rows read the same, so each one is named with the title of its row
    let name = format!("{}: {}", row.button, row.title);
    view! {
        <li>
            <b class="todo-gain">{row.gain}</b>
            <div>
                <h3>{row.title}</h3>
                <p>{row.note}</p>
            </div>
            <A href=row.section.path() attr:class="todo-action" attr:aria-label=name>
                {row.button}
            </A>
        </li>
    }
}

/// The failures of the last days, then a row for each section nothing else on the page speaks of
#[component]
fn RestBlock(screen: Memo<OverviewView>) -> impl IntoView {
    let store = PreferencesStore::get();
    let rest = block(screen, |page| page.rest.clone());
    view! {
        <section class="overview-rest">
            <h2>{move || store.locale().texts().overview.rest_title}</h2>
            {move || {
                rest.get()
                    .map(|rest| {
                        view! {
                            <StripFigure strip=rest.strip />
                            <ul>{rest.facts.into_iter().map(fact_row).collect_view()}</ul>
                        }
                    })
            }}
        </section>
    }
}

/// A bar per day; the caption carries the count, so the bars are hidden from assistive technology
#[component]
fn StripFigure(strip: Result<Strip, &'static str>) -> impl IntoView {
    let store = PreferencesStore::get();
    match strip {
        Err(message) => view! {
            <p class="strip-missing">
                <b>{move || Module::Errors.title(store.locale())}</b>
                <span>{message}</span>
            </p>
        }
        .into_any(),
        Ok(strip) => view! {
            <figure class="strip">
                <figcaption>
                    <b>{strip.title}</b>
                    <span>{strip.last}</span>
                </figcaption>
                <div aria-hidden="true">
                    {strip
                        .days
                        .into_iter()
                        .map(|day| view! { <i data-day=day.code()></i> })
                        .collect_view()}
                </div>
            </figure>
        }
        .into_any(),
    }
}

fn fact_row(fact: Fact) -> impl IntoView {
    let store = PreferencesStore::get();
    let module = fact.module;
    let is_failed = fact.value.is_err();
    view! {
        <li>
            <Glyph icon=icon_of(module.section()) />
            <span>{move || module.title(store.locale())}</span>
            <b class:failed=is_failed>{fact.value.unwrap_or_else(str::to_owned)}</b>
        </li>
    }
}

/// The four reading tiles
#[component]
fn Readings(screen: Memo<OverviewView>) -> impl IntoView {
    let readings = block(screen, |page| page.readings.clone());
    view! {
        <ul class="overview-readings">
            {move || {
                readings.get().map(|readings| readings.into_iter().map(reading_tile).collect_view())
            }}
        </ul>
    }
}

fn reading_tile(reading: Reading) -> impl IntoView {
    let body = match reading.view {
        ReadingView::Missing(message) => {
            view! { <p class="reading-missing">{message}</p> }.into_any()
        }
        ReadingView::Ready(ready) => view! {
            <p class="reading-figure">
                <b>{ready.figure.digits}</b>
                " "
                <span>{ready.figure.unit}</span>
            </p>
            <p class="reading-status" data-tone=ready.tone.map(Tone::code)>
                {ready.status}
            </p>
            <DotsFigure dots=ready.dots />
        }
        .into_any(),
    };
    view! {
        <li data-kind=reading.kind.code()>
            <h2>
                <Glyph icon=reading.icon />
                <span>{reading.title}</span>
            </h2>
            {body}
        </li>
    }
}
