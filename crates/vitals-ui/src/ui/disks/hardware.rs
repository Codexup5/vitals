//! The volumes and the drives of the Disks page: a bar for each volume, two lines for each drive. A block Windows
//! answered nothing for says so and offers to read again; the other one stands.

use leptos::prelude::*;

use super::super::widgets::Tag;
use super::SYSTEM_DRIVE;
use crate::i18n::Locale;
use crate::views::disks::{DisksView, DriveRow, Shown, VolumeRow, disks_view};

/// The height of the view box of a bar; its width is the hundred percent of the volume
const BAR_HEIGHT: u8 = 14;

#[component]
pub fn Hardware(
    shown: Memo<Shown>,
    on_retry: Callback<()>,
    locale: Signal<Locale>,
) -> impl IntoView {
    let rows = Memo::new(move |_| {
        let locale = locale.get();
        let answer = shown.with(|shown| shown.overview.clone().map(Ok));
        match disks_view(answer.as_ref(), None, SYSTEM_DRIVE, locale) {
            DisksView::Ready {
                volumes, drives, ..
            } => (volumes, drives),
            DisksView::Loading | DisksView::Error(_) | DisksView::Empty => (Vec::new(), Vec::new()),
        }
    });
    let texts = move || &locale.get().texts().disks;
    let retry = move || locale.get().texts().common.retry;

    view! {
        <div class="disks-foot">
            <section class="card disks-hardware" aria-labelledby="disks-volumes-title">
                <h2 id="disks-volumes-title">{move || texts().fill_title}</h2>
                {move || {
                    let volumes = rows.with(|(volumes, _)| volumes.clone());
                    if volumes.is_empty() {
                        view! {
                            <Unanswered text=texts().volumes_unanswered retry=retry() on_retry />
                        }
                            .into_any()
                    } else {
                        view! { <Volumes volumes /> }.into_any()
                    }
                }}
            </section>
            <section class="card disks-hardware" aria-labelledby="disks-drives-title">
                <h2 id="disks-drives-title">{move || texts().health_title}</h2>
                {move || {
                    let drives = rows.with(|(_, drives)| drives.clone());
                    if drives.is_empty() {
                        view! {
                            <Unanswered text=texts().drives_unanswered retry=retry() on_retry />
                        }
                            .into_any()
                    } else {
                        view! { <Drives drives /> }.into_any()
                    }
                }}
            </section>
        </div>
    }
}

/// An empty answer: what did not come, and the button that reads the overview again
#[component]
fn Unanswered(text: &'static str, retry: &'static str, on_retry: Callback<()>) -> impl IntoView {
    view! {
        <p>{text}</p>
        <button type="button" on:click=move |_| on_retry.run(())>
            {retry}
        </button>
    }
}

/// The share is said in words; the bar only repeats it
#[component]
fn Volumes(volumes: Vec<VolumeRow>) -> impl IntoView {
    view! {
        <ul class="disks-volumes">
            {volumes
                .into_iter()
                .map(|volume| {
                    view! {
                        <li>
                            <p class="disks-line">
                                <b>{volume.name}</b>
                                <span>{volume.share}</span>
                            </p>
                            <svg
                                class="disks-fill"
                                viewBox=format!("0 0 100 {BAR_HEIGHT}")
                                preserveAspectRatio="none"
                                aria-hidden="true"
                            >
                                <rect width=volume.used_percent height=BAR_HEIGHT />
                            </svg>
                            <p class="muted">{volume.used_of}</p>
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}

#[component]
fn Drives(drives: Vec<DriveRow>) -> impl IntoView {
    view! {
        <ul class="disks-drives">
            {drives
                .into_iter()
                .map(|drive| {
                    view! {
                        <li>
                            <p class="disks-line">
                                <b>{drive.name}</b>
                                <Tag tone=drive.health_tone>{drive.health}</Tag>
                            </p>
                            <p class="muted">{drive.counters}</p>
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}
