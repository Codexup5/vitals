//! The two cleanup lists: what is safe to delete and what to check one by one. A row has its tick, and opens to its
//! note, its path and the way to Explorer.

use std::collections::BTreeSet;

use leptos::prelude::*;

use super::super::icons::{Glyph, Icon};
use super::super::widgets::Tag;
use crate::i18n::Locale;
use crate::texts::DisksPage;
use crate::views::disks::Tone;
use crate::views::disks::lists::{CleanupLists, CleanupRow, ticked_count, ticked_label};
use crate::views::disks::map::Fate;

/// What a row reads and whom it tells
#[derive(Clone, Copy)]
pub struct RowWiring {
    /// The ids of the ticked items
    pub ticked: Memo<Vec<String>>,
    /// A scan, a preview, the dialog or a cleanup is on: no tick changes
    pub locked: Signal<bool>,
    pub on_tick: Callback<(String, bool)>,
    pub on_reveal: Callback<String>,
}

#[component]
pub fn Lists(
    lists: Memo<Option<CleanupLists>>,
    wiring: RowWiring,
    reveal_failed: RwSignal<bool>,
    locale: Signal<Locale>,
) -> impl IntoView {
    // Kept here, not in a row: a refresh of the lists draws the rows anew
    let open = RwSignal::new(BTreeSet::<String>::new());
    view! {
        <div class="disks-lists">
            {move || {
                let texts = &locale.get().texts().disks;
                lists
                    .get()
                    .map(|lists| {
                        if lists.is_empty() {
                            view! { <BareList title=texts.lists_title text=texts.lists_empty /> }
                                .into_any()
                        } else {
                            view! { <BothLists lists wiring open locale=locale.get() /> }.into_any()
                        }
                    })
            }}
            {move || {
                reveal_failed
                    .get()
                    .then(|| {
                        view! {
                            <p role="alert" class="muted">
                                {locale.get().texts().disks.reveal_failed}
                            </p>
                        }
                    })
            }}
        </div>
    }
}

#[component]
fn BareList(
    title: &'static str,
    text: &'static str,
    /// The word of the map whose colour stands before the title; none for the two lists in one
    #[prop(optional)]
    fate: Option<Fate>,
) -> impl IntoView {
    view! {
        <section class="card disks-list" aria-label=title>
            <h2 data-fate=fate.map(Fate::code)>{title}</h2>
            <p class="muted">{text}</p>
        </section>
    }
}

#[component]
fn BothLists(
    lists: CleanupLists,
    wiring: RowWiring,
    open: RwSignal<BTreeSet<String>>,
    locale: Locale,
) -> impl IntoView {
    let texts = &locale.texts().disks;
    let CleanupLists { safe, review } = lists;
    let safe_ids: Vec<String> = safe.iter().map(|row| row.id.clone()).collect();
    let summary = Signal::derive(move || {
        let ticked = wiring.ticked.with(|ticked| ticked_count(&safe_ids, ticked));
        ticked_label(ticked, safe_ids.len(), locale)
    });
    let review_sum = review.sum;

    view! {
        {if safe.is_empty() {
            view! { <BareList title=texts.safe_list text=texts.list_empty fate=Fate::Safe /> }.into_any()
        } else {
            view! {
                <section class="card disks-list" aria-label=texts.safe_list>
                    <header>
                        <h2 data-fate=Fate::Safe.code()>{texts.safe_list}</h2>
                        <span>{move || summary.get()}</span>
                    </header>
                    <Rows rows=safe list="safe" wiring open texts />
                </section>
            }
                .into_any()
        }}
        {if review.rows.is_empty() {
            view! { <BareList title=texts.check_list text=texts.list_empty fate=Fate::Check /> }.into_any()
        } else {
            view! {
                <section class="card disks-list" aria-label=texts.check_list>
                    <header>
                        <h2 data-fate=Fate::Check.code()>{texts.check_list}</h2>
                        <span>{review_sum}</span>
                    </header>
                    <p class="muted">{texts.check_hint}</p>
                    <Rows rows=review.rows list="check" wiring open texts />
                </section>
            }
                .into_any()
        }}
    }
}

#[component]
fn Rows(
    rows: Vec<CleanupRow>,
    list: &'static str,
    wiring: RowWiring,
    open: RwSignal<BTreeSet<String>>,
    texts: &'static DisksPage,
) -> impl IntoView {
    view! {
        <ul>
            {rows
                .into_iter()
                .enumerate()
                .map(|(index, row)| {
                    let panel = format!("disks-{list}-{index}");
                    view! { <Row row panel wiring open texts /> }
                })
                .collect_view()}
        </ul>
    }
}

#[component]
fn Row(
    row: CleanupRow,
    /// The id of the part the chevron opens
    panel: String,
    wiring: RowWiring,
    open: RwSignal<BTreeSet<String>>,
    texts: &'static DisksPage,
) -> impl IntoView {
    let id = StoredValue::new(row.id);
    let is_open = move || id.with_value(|id| open.with(|open| open.contains(id)));
    let toggle = move || {
        let id = id.get_value();
        open.update(|open| {
            if !open.remove(&id) {
                open.insert(id);
            }
        });
    };
    let name = view! {
        <span class="disks-name">
            <span class="row-title">{row.title}</span>
            {(!row.can_tick).then(|| view! { " " <Tag tone=Tone::Accent>{texts.by_hand}</Tag> })}
            {row.second_line.map(|line| view! { <small class="muted">{line}</small> })}
        </span>
        <span class="mono nowrap">{row.size}</span>
    };

    view! {
        <li>
            <div class="disks-row">
                {if row.can_tick {
                    view! {
                        <label class="row-check disks-pick">
                            <input
                                type="checkbox"
                                prop:checked=move || {
                                    id.with_value(|id| {
                                        wiring.ticked.with(|ticked| ticked.contains(id))
                                    })
                                }
                                disabled=move || wiring.locked.get()
                                on:change=move |event| {
                                    wiring
                                        .on_tick
                                        .run((id.get_value(), event_target_checked(&event)));
                                }
                            />
                            {name}
                        </label>
                    }
                        .into_any()
                } else {
                    view! {
                        <div class="disks-pick">
                            <span class="disks-no-tick"></span>
                            {name}
                        </div>
                    }
                        .into_any()
                }}
                <button
                    type="button"
                    class="disks-open"
                    aria-label=(texts.details)(row.title)
                    aria-expanded=move || is_open().to_string()
                    aria-controls=panel.clone()
                    on:click=move |_| toggle()
                >
                    <Glyph icon=Icon::Chevron />
                </button>
            </div>
            <div class="disks-more" id=panel hidden=move || !is_open()>
                <p>{row.note}</p>
                {row
                    .path
                    .map(|path| {
                        let target = path.clone();
                        view! {
                            <p class="muted wrap">{path}</p>
                            <button
                                type="button"
                                on:click=move |_| wiring.on_reveal.run(target.clone())
                            >
                                {texts.reveal}
                            </button>
                        }
                    })}
            </div>
        </li>
    }
}
