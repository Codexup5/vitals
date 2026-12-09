//! The runners screen: a card per runner and one Docker card with its containers and the gaming and coding modes.
//! Stopping Docker and WSL stops other work, so the gaming mode asks once more in a dialog; while a switch runs the
//! screen asks how far it got once a second.

use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use vitals_ipc::{Mode, ModeStartArgs, ModeStatus, RunnersOverview, command};

use super::icons::Icon;
use super::widgets::{ConfirmDialog, Empty, Eyebrow, Failure, Skeleton, SkeletonKind, Tag};
use crate::i18n::Locale;
use crate::ipc::{self, IpcError};
use crate::preferences::PreferencesStore;
use crate::views::disks::Tone;
use crate::views::runners::{DockerCard, RunnerRow, RunnersView, mode_line, runners_view};

const STATUS_POLL: Duration = Duration::from_secs(1);

type Answer<T> = LocalResource<Result<T, IpcError>>;

fn is_switching(status: Answer<ModeStatus>) -> bool {
    status
        .get()
        .and_then(Result::ok)
        .is_some_and(|status| status.switching.is_some())
}

/// Polls the switch once a second while it runs; when it ends, the runners and containers are read again.
fn watch_mode(status: Answer<ModeStatus>, overview: Answer<RunnersOverview>) {
    let was_switching = StoredValue::new(false);
    Effect::new(move |_| {
        let switching = is_switching(status);
        if was_switching.get_value() && !switching {
            overview.refetch();
        }
        was_switching.set_value(switching);
    });
    if let Ok(poll) = set_interval_with_handle(
        move || {
            if was_switching.get_value() {
                status.refetch();
            }
        },
        STATUS_POLL,
    ) {
        on_cleanup(move || poll.clear());
    }
}

#[component]
pub fn RunnersPage() -> impl IntoView {
    let store = PreferencesStore::get();
    let locale = move || store.locale();
    let overview = LocalResource::new(|| async {
        ipc::call::<RunnersOverview, _>(command::RUNNERS_OVERVIEW, &()).await
    });
    let status = LocalResource::new(|| async {
        ipc::call::<ModeStatus, _>(command::MODE_STATUS, &()).await
    });
    watch_mode(status, overview);

    let view_model = move || {
        let answer = overview.get();
        let answer = answer
            .as_ref()
            .map(|answer| answer.as_ref().map_err(|error| error.text(locale())));
        runners_view(answer, locale())
    };

    view! {
        <main class="page">
            <header class="page-header">
                <div class="page-heading">
                    <Eyebrow>{move || locale().texts().runners.eyebrow}</Eyebrow>
                    <h1>{move || locale().texts().runners.title}</h1>
                    <div class="scan">
                        <button type="button" on:click=move |_| overview.refetch()>
                            {move || locale().texts().runners.refresh}
                        </button>
                    </div>
                </div>
            </header>
            {move || match view_model() {
                RunnersView::Loading => view! { <Skeleton kind=SkeletonKind::Tiles(3) /> }.into_any(),
                RunnersView::Error(message) => {
                    view! { <Failure message retry=locale().texts().common.retry on_retry=move || overview.refetch() /> }
                        .into_any()
                }
                RunnersView::Ready(ready) if ready.is_empty => {
                    view! { <Empty text=locale().texts().runners.no_runners icon=Icon::Runners /> }.into_any()
                }
                RunnersView::Ready(ready) => {
                    view! {
                        <Runners rows=ready.runners note=ready.github_note locale=locale() />
                        <Docker card=ready.docker label=ready.docker_label tone=ready.docker_tone status locale=Signal::derive(locale) />
                    }
                        .into_any()
                }
            }}
        </main>
    }
}

#[component]
fn Runners(rows: Vec<RunnerRow>, note: Option<&'static str>, locale: Locale) -> impl IntoView {
    let texts = &locale.texts().runners;
    let is_empty = rows.is_empty();
    view! {
        <section class="section" aria-labelledby="runners-title">
            <h2 id="runners-title">{texts.runners_title}</h2>
            <p class="muted">{texts.runners_hint}</p>
            {note.map(|note| view! { <p role="status" class="notice">{note}</p> })}
            {is_empty.then(|| view! { <p class="muted">{texts.no_runners}</p> })}
            <ul class="runner-grid">
                {rows
                    .into_iter()
                    .map(|row| {
                        view! {
                            <li class="card runner-card">
                                <div class="runner-head">
                                    <h3>{row.name}</h3>
                                    <Tag tone=row.github.1>{row.github.0}</Tag>
                                </div>
                                <span class="mono muted wrap">{row.repo}</span>
                                <div class="row-tags">
                                    {row.busy.map(|word| view! { <Tag tone=Tone::Accent>{word}</Tag> })}
                                    {row.local.map(|(word, tone)| view! { <Tag tone>{word}</Tag> })}
                                    {(!row.labels.is_empty()).then(|| view! { <span class="mono muted">{row.labels}</span> })}
                                </div>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </section>
    }
}

#[component]
fn Docker(
    card: DockerCard,
    label: String,
    tone: Tone,
    status: Answer<ModeStatus>,
    locale: Signal<Locale>,
) -> impl IntoView {
    let texts = &locale.get().texts().runners;
    view! {
        <section class="card docker-card" aria-labelledby="docker-title">
            <header class="section-header">
                <h2 id="docker-title">{texts.docker_title}</h2>
                <Tag tone>{label}</Tag>
            </header>
            {if card.is_empty {
                view! { <p class="muted">{texts.no_containers}</p> }.into_any()
            } else {
                view! {
                    <div class="table-card">
                        <table>
                            <thead>
                                <tr>
                                    <th scope="col">{texts.col_container}</th>
                                    <th scope="col">{texts.col_image}</th>
                                    <th scope="col">{texts.col_status}</th>
                                    <th scope="col">{texts.col_state}</th>
                                </tr>
                            </thead>
                            {card
                                .projects
                                .into_iter()
                                .map(|group| {
                                    view! {
                                        <tbody>
                                            <tr class="project-row">
                                                <th scope="rowgroup" colspan="4">{group.title}</th>
                                            </tr>
                                            {group
                                                .rows
                                                .into_iter()
                                                .map(|row| {
                                                    view! {
                                                        <tr>
                                                            <td>{row.name}</td>
                                                            <td class="mono muted">{row.image}</td>
                                                            <td class="muted">{row.status}</td>
                                                            <td>
                                                                <Tag tone=row.state.1>{row.state.0}</Tag>
                                                            </td>
                                                        </tr>
                                                    }
                                                })
                                                .collect_view()}
                                        </tbody>
                                    }
                                })
                                .collect_view()}
                        </table>
                    </div>
                }
                    .into_any()
            }}
            <Modes status running=card.running locale />
        </section>
    }
}

#[component]
fn Modes(status: Answer<ModeStatus>, running: usize, locale: Signal<Locale>) -> impl IntoView {
    let texts = move || &locale.get().texts().runners;
    let is_confirming = RwSignal::new(false);
    let failed = RwSignal::new(false);
    let start = move |mode: Mode| {
        is_confirming.set(false);
        failed.set(false);
        spawn_local(async move {
            let answer: Result<bool, IpcError> =
                ipc::call(command::MODE_START, &ModeStartArgs { mode }).await;
            // The page may be gone by the time the core answers
            if failed.try_set(answer.is_err()).is_none() {
                status.refetch();
            }
        });
    };
    let line = move || {
        status
            .get()
            .and_then(Result::ok)
            .and_then(|status| mode_line(&status, locale.get()))
    };
    view! {
        <div class="modes">
            <h3>{move || texts().modes_title}</h3>
            <p class="muted">{move || texts().modes_hint}</p>
            <div class="mode-choices">
                <div class="mode-choice">
                    <button
                        type="button"
                        disabled=move || is_switching(status)
                        aria-busy=move || is_switching(status).to_string()
                        on:click=move |_| is_confirming.set(true)
                    >
                        {move || texts().gaming}
                    </button>
                    <span class="muted">{move || texts().gaming_hint}</span>
                </div>
                <div class="mode-choice">
                    <button
                        type="button"
                        disabled=move || is_switching(status)
                        aria-busy=move || is_switching(status).to_string()
                        on:click=move |_| start(Mode::Coding)
                    >
                        {move || texts().coding}
                    </button>
                    <span class="muted">{move || texts().coding_hint}</span>
                </div>
            </div>
            {move || line().map(|(text, tone)| view! { <p role="status" class="mode-line" data-tone=tone.code()>{text}</p> })}
            {move || failed.get().then(|| view! { <p role="alert">{texts().mode_failed}</p> })}
            <ConfirmDialog
                open=is_confirming.into()
                title=texts().gaming_confirm_title
                confirm=texts().stop
                cancel=texts().cancel
                on_confirm=move || start(Mode::Gaming)
                on_cancel=move || is_confirming.set(false)
            >
                <p>{(texts().gaming_confirm)(running)}</p>
            </ConfirmDialog>
        </div>
    }
}
