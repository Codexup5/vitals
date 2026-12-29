//! The verdict of the Disks page: the words with their one button, and the dark panel with drive C as a hundred
//! squares and the two big readings.

use std::fmt::Write as _;

use leptos::prelude::*;

use crate::views::disks::verdict::{Deed, DisksVerdict, Reading};

/// The block keeps its elements while its words change: the live regions announce, and the button keeps the focus
#[component]
pub fn VerdictBlock(verdict: Memo<Option<DisksVerdict>>, on_deed: Callback<Deed>) -> impl IntoView {
    let mood =
        Memo::new(move |_| verdict.with(|shown| shown.as_ref().map(|verdict| verdict.mood.code())));
    view! {
        <section
            class="disks-verdict"
            data-mood=move || mood.get()
            aria-labelledby="disks-verdict-title"
        >
            <Told verdict on_deed />
            <Screen verdict />
        </section>
    }
}

/// The headline and the sentence are read aloud as they change; the counter of a running scan is not
#[component]
fn Told(verdict: Memo<Option<DisksVerdict>>, on_deed: Callback<Deed>) -> impl IntoView {
    let headline = Memo::new(move |_| {
        verdict.with(|shown| shown.as_ref().map(|verdict| verdict.headline.clone()))
    });
    let sentence = Memo::new(move |_| {
        verdict.with(|shown| {
            shown
                .as_ref()
                .map(|verdict| (verdict.warning, verdict.sentence.clone()))
        })
    });
    let report = Memo::new(move |_| {
        verdict.with(|shown| shown.as_ref().map(|verdict| verdict.report.clone()))
    });
    let counter = Memo::new(move |_| {
        verdict.with(|shown| shown.as_ref().and_then(|verdict| verdict.counter.clone()))
    });
    let alert =
        Memo::new(move |_| verdict.with(|shown| shown.as_ref().and_then(|verdict| verdict.alert)));
    let button = Memo::new(move |_| {
        verdict.with(|shown| shown.as_ref().and_then(|verdict| verdict.button.clone()))
    });
    let is_busy =
        move || button.with(|button| button.as_ref().is_some_and(|button| button.is_busy));

    view! {
        <div class="disks-told">
            <div class="disks-words">
                <div class="disks-words" role="status">
                    <h2 id="disks-verdict-title">{move || headline.get()}</h2>
                    {move || {
                        sentence
                            .get()
                            .filter(|(_, sentence)| !sentence.is_empty())
                            .map(|(warning, sentence)| {
                                view! {
                                    <p>
                                        {warning.map(|warning| view! { <strong>{warning} " "</strong> })}
                                        {sentence}
                                    </p>
                                }
                            })
                    }}
                    {move || {
                        report
                            .get()
                            .map(|lines| {
                                lines.into_iter().map(|line| view! { <p>{line}</p> }).collect_view()
                            })
                    }}
                </div>
                {move || counter.get().map(|counter| view! { <p>{counter}</p> })}
                {move || alert.get().map(|alert| view! { <p role="alert">{alert}</p> })}
            </div>
            <Show when=move || button.with(Option::is_some)>
                <button
                    type="button"
                    class="disks-act"
                    disabled=is_busy
                    aria-busy=move || is_busy().to_string()
                    on:click=move |_| {
                        if let Some(button) = button.get_untracked() {
                            on_deed.run(button.deed);
                        }
                    }
                >
                    {move || button.with(|button| button.as_ref().map(|button| button.label))}
                </button>
            </Show>
        </div>
    }
}

/// The panel; absent when Windows answered nothing about drive C
#[component]
fn Screen(verdict: Memo<Option<DisksVerdict>>) -> impl IntoView {
    let panel = Memo::new(move |_| {
        verdict.with(|shown| shown.as_ref().and_then(|verdict| verdict.panel.clone()))
    });
    let squares = Memo::new(move |_| {
        panel.with(|panel| {
            panel
                .as_ref()
                .map(|panel| (panel.label.clone(), panel.lit, panel.green, panel.empty))
        })
    });
    let caption = Memo::new(move |_| panel.with(|panel| panel.as_ref().map(|panel| panel.caption)));
    let now = Memo::new(move |_| panel.with(|panel| panel.as_ref().map(|panel| panel.now.clone())));
    let after = Memo::new(move |_| {
        panel.with(|panel| panel.as_ref().and_then(|panel| panel.after.clone()))
    });

    view! {
        <Show when=move || panel.with(Option::is_some)>
            <div class="disks-panel">
                {move || {
                    squares
                        .get()
                        .map(|(label, lit, green, empty)| view! { <Squares label lit green empty /> })
                }}
                <p class="disks-caption">{move || caption.get()}</p>
                <div class="disks-readings" aria-live="polite" aria-atomic="true">
                    {move || now.get().map(|reading| view! { <BigReading reading /> })}
                    {move || after.get().map(|reading| view! { <BigReading reading tone="good" /> })}
                </div>
            </div>
        </Show>
    }
}

/// A square is a percent of the drive: 25 in a row, one path for each of the three kinds
#[component]
fn Squares(label: String, lit: u8, green: u8, empty: u8) -> impl IntoView {
    // a square of 10 with corners of 2, 2 apart from the next one
    let path = |from: u8, count: u8| -> String {
        (from..from.saturating_add(count)).fold(String::new(), |mut path, index| {
            // writing into a String cannot fail
            let _ = write!(
                path,
                "M{} {}h6a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2h-6a2 2 0 0 1-2-2v-6a2 2 0 0 1 2-2z",
                u32::from(index % 25) * 12 + 2,
                u32::from(index / 25) * 12,
            );
            path
        })
    };
    view! {
        <svg class="disks-squares" viewBox="0 0 298 46" role="img" aria-label=label>
            <path data-share="used" d=path(0, lit) />
            <path data-share="freed" d=path(lit, green) />
            <path data-share="free" d=path(lit.saturating_add(green), empty) />
        </svg>
    }
}

#[component]
fn BigReading(reading: Reading, #[prop(optional)] tone: Option<&'static str>) -> impl IntoView {
    view! {
        <p class="disks-reading" data-tone=tone>
            <span>{reading.label}</span>
            {reading.up_to.map(|up_to| view! { <small>{up_to} " "</small> })}
            <b>{reading.figure.digits}</b>
            " "
            <i>{reading.figure.unit}</i>
        </p>
    }
}
