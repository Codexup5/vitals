//! The top of the Disks page: the title with the time of the scan, what the page has no answer for, and the block that
//! stands in place of the lists and the map before the first scan.

use leptos::prelude::*;

use super::scan_of;
use crate::i18n::Locale;
use crate::ui::widgets::{Failure, Skeleton, SkeletonKind};
use crate::views::disks::lists::CleanupLists;
use crate::views::disks::{PageState, Shown, scan_label};

/// The title with the time of the scan; "Scan again" stands here only while a list has items: without them the button
/// of the verdict scans
#[component]
pub fn Heading(
    shown: Memo<Shown>,
    lists: Memo<Option<CleanupLists>>,
    locked: Signal<bool>,
    scan_busy: Signal<bool>,
    on_scan: impl Fn() + Copy + Send + Sync + 'static,
    locale: Signal<Locale>,
) -> impl IntoView {
    let scanned = Memo::new(move |_| {
        let locale = locale.get();
        shown.with(|shown| scan_of(shown).map(|_| scan_label(shown.overview.as_ref(), locale)))
    });
    let has_items = Memo::new(move |_| {
        lists.with(|lists| lists.as_ref().is_some_and(|lists| !lists.is_empty()))
    });
    view! {
        <header class="disks-head">
            <h1>{move || locale.get().texts().disks.title}</h1>
            {move || scanned.get().map(|scanned| view! { <p class="muted">{scanned}</p> })}
            <Show when=move || has_items.get()>
                <button
                    type="button"
                    // not `disabled`, so the pressed button keeps the focus while the scan runs
                    aria-disabled=move || locked.get().to_string()
                    aria-busy=move || scan_busy.get().to_string()
                    on:click=move |_| {
                        if !locked.get_untracked() {
                            on_scan();
                        }
                    }
                >
                    {move || locale.get().texts().disks.scan_again}
                </button>
            </Show>
        </header>
    }
}

/// What the page has no answer for: a scan that did not start, an overview that failed or is still on its way
#[component]
pub fn Unread(
    shown: Memo<Shown>,
    page: Memo<PageState>,
    scan_failed: RwSignal<bool>,
    on_retry: impl Fn() + Copy + Send + Sync + 'static,
    locale: Signal<Locale>,
) -> impl IntoView {
    let failed = Memo::new(move |_| {
        shown.with(|shown| shown.error.as_ref().map(|error| error.text(locale.get())))
    });
    view! {
        {move || {
            scan_failed
                .get()
                .then(|| view! { <p role="alert">{locale.get().texts().disks.scan_failed}</p> })
        }}
        {move || {
            failed
                .get()
                .map(|message| {
                    view! { <Failure message retry=locale.get().texts().common.retry on_retry /> }
                })
        }}
        {move || match page.get() {
            PageState::Loading => {
                Some(
                    view! {
                        <div class="disks-wait">
                            {(0..5)
                                .map(|_| view! { <Skeleton kind=SkeletonKind::Block /> })
                                .collect_view()}
                        </div>
                    },
                )
            }
            PageState::Failed | PageState::Unscanned | PageState::Ready => None,
        }}
    }
}

/// Where the lists and the map will stand, before the first scan
#[component]
pub fn Unscanned(locale: Signal<Locale>) -> impl IntoView {
    view! {
        <section class="card disks-soon">
            <p class="muted">{move || locale.get().texts().disks.unscanned_hint}</p>
        </section>
    }
}
