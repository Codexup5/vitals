//! Small pieces every screen uses.

use leptos::html;
use leptos::prelude::*;

use super::icons::{Glyph, Icon};
use crate::views::disks::Tone;
use crate::views::network::Stat;

/// The mono label above a heading: what the section is and where its data comes from
#[component]
pub fn Eyebrow(children: Children) -> impl IntoView {
    view! { <p class="eyebrow">{children()}</p> }
}

/// A soft pill for a state or a total: it always carries its word, the tone only repeats it
#[component]
pub fn Tag(tone: Tone, children: Children) -> impl IntoView {
    view! { <span class="tag" data-tone=tone.code()>{children()}</span> }
}

/// What happened and how to try again, in place of a block that did not load: a banner across the block
#[component]
pub fn Failure(
    message: &'static str,
    retry: &'static str,
    on_retry: impl Fn() + 'static,
) -> impl IntoView {
    view! {
        <div role="alert" class="banner">
            <Glyph icon=Icon::Alert />
            <p>{message}</p>
            <button type="button" on:click=move |_| on_retry()>
                {retry}
            </button>
        </div>
    }
}

/// The shape of a block while it loads
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkeletonKind {
    /// One block as high as a chart
    Block,
    /// This many table rows
    Rows(usize),
    /// This many tiles side by side
    Tiles(usize),
}

/// A static block shaped like the content while it loads: no pulsing
#[component]
pub fn Skeleton(kind: SkeletonKind) -> impl IntoView {
    match kind {
        SkeletonKind::Block => view! { <div class="skeleton" aria-busy="true"></div> }.into_any(),
        SkeletonKind::Rows(count) => view! {
            <div class="skeleton-rows" aria-busy="true">
                {(0..count).map(|_| view! { <div class="skeleton-row"></div> }).collect_view()}
            </div>
        }
        .into_any(),
        SkeletonKind::Tiles(count) => view! {
            <div class="skeleton-tiles" aria-busy="true">
                {(0..count).map(|_| view! { <div class="skeleton-tile"></div> }).collect_view()}
            </div>
        }
        .into_any(),
    }
}

/// A block with nothing to show: a glyph and a line of text, centered
#[component]
pub fn Empty(text: &'static str, #[prop(default = Icon::Empty)] icon: Icon) -> impl IntoView {
    view! {
        <div class="empty">
            <Glyph icon />
            <p>{text}</p>
        </div>
    }
}

/// How the confirm button looks: the main action, or one that cannot be undone
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmTone {
    Primary,
    Danger,
}

impl ConfirmTone {
    const fn class(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Danger => "danger",
        }
    }
}

/// A question in a tile in the middle of the window over a dimmed backdrop: a native modal `<dialog>`, so the focus
/// stays inside it and Escape asks to close it. The focus starts on Cancel; the owner of `open` closes the dialog.
#[component]
pub fn ConfirmDialog(
    open: Signal<bool>,
    title: &'static str,
    confirm: &'static str,
    cancel: &'static str,
    #[prop(default = ConfirmTone::Primary)] tone: ConfirmTone,
    on_confirm: impl Fn() + Copy + 'static,
    on_cancel: impl Fn() + Copy + 'static,
    /// The body: what will happen
    children: Children,
) -> impl IntoView {
    let dialog = NodeRef::<html::Dialog>::new();
    Effect::new(move |_| {
        let Some(element) = dialog.get() else {
            return;
        };
        if open.get() {
            if !element.open() {
                let _ = element.show_modal();
            }
        } else if element.open() {
            element.close();
        }
    });
    view! {
        <dialog
            node_ref=dialog
            class="confirm-dialog"
            aria-labelledby="confirm-dialog-title"
            on:cancel=move |event: leptos::ev::Event| {
                event.prevent_default();
                on_cancel();
            }
        >
            <h2 id="confirm-dialog-title">{title}</h2>
            <div class="confirm-dialog-body">{children()}</div>
            <div class="confirm-dialog-actions">
                <button type="button" class=tone.class() on:click=move |_| on_confirm()>
                    {confirm}
                </button>
                <button type="button" autofocus on:click=move |_| on_cancel()>
                    {cancel}
                </button>
            </div>
        </dialog>
    }
}

/// The counters above a screen: a value, its label, a hint; the tone only repeats what the value says
#[component]
pub fn Stats(stats: Vec<Stat>) -> impl IntoView {
    view! {
        <ul class="stats">
            {stats
                .into_iter()
                .map(|stat| {
                    view! {
                        <li class="stat" data-tone=stat.tone.map(Tone::code)>
                            <span class="stat-value">{stat.value}</span>
                            <span>{stat.label}</span>
                            {stat.hint.map(|hint| view! { <span class="muted">{hint}</span> })}
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}
