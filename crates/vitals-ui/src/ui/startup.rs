//! The startup screen: the programs Windows starts at sign-in, each with a button to turn it off or on again, and the
//! services, which another maker's can start manually and back. Every change is reversible, so it needs no second
//! question; one that needs admin rights waits for the UAC prompt.

use leptos::prelude::*;
use leptos::task::spawn_local;
use vitals_ipc::{
    ChangeOutcome, ServiceSetArgs, ServicesOverview, StartupOverview, StartupSetArgs, command,
};

use super::icons::Icon;
use super::widgets::{Empty, Eyebrow, Failure, Skeleton, SkeletonKind, Stats, Tag};
use crate::i18n::Locale;
use crate::ipc::{self, IpcError};
use crate::preferences::PreferencesStore;
use crate::views::services::{ServiceAction, ServiceRow, ServicesView, services_view};
use crate::views::startup::{RowAction, StartupGroupRows, StartupRow, StartupView, startup_view};

type Answer<T> = LocalResource<Result<T, IpcError>>;

/// What the last change said, when it needs saying
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Notice {
    Declined,
    Failed,
}

#[component]
pub fn StartupPage() -> impl IntoView {
    let store = PreferencesStore::get();
    let locale = move || store.locale();
    let overview = LocalResource::new(|| async {
        ipc::call::<StartupOverview, _>(command::STARTUP_OVERVIEW, &()).await
    });
    let services = LocalResource::new(|| async {
        ipc::call::<ServicesOverview, _>(command::SERVICES_OVERVIEW, &()).await
    });
    let view_model = move || {
        let answer = overview.get();
        let answer = answer
            .as_ref()
            .map(|answer| answer.as_ref().map_err(|error| error.text(locale())));
        startup_view(answer, locale())
    };

    view! {
        <main class="page">
            <header class="page-header">
                <div class="page-heading">
                    <Eyebrow>{move || locale().texts().startup.eyebrow}</Eyebrow>
                    <h1>{move || locale().texts().startup.title}</h1>
                    <div class="scan">
                        <button
                            type="button"
                            on:click=move |_| {
                                overview.refetch();
                                services.refetch();
                            }
                        >
                            {move || locale().texts().startup.refresh}
                        </button>
                    </div>
                </div>
            </header>
            {move || match view_model() {
                StartupView::Loading => view! { <Skeleton kind=SkeletonKind::Rows(6) /> }.into_any(),
                StartupView::Error(message) => {
                    view! { <Failure message retry=locale().texts().common.retry on_retry=move || overview.refetch() /> }
                        .into_any()
                }
                StartupView::Empty => {
                    view! { <Empty text=locale().texts().startup.empty icon=Icon::Startup /> }.into_any()
                }
                StartupView::Ready(ready) => {
                    view! {
                        <Stats stats=ready.stats />
                        <Programs groups=ready.groups note=ready.boots_note overview locale=Signal::derive(locale) />
                    }
                        .into_any()
                }
            }}
            <Services overview=services locale=Signal::derive(locale) />
        </main>
    }
}

#[component]
fn Services(overview: Answer<ServicesOverview>, locale: Signal<Locale>) -> impl IntoView {
    let texts = move || &locale.get().texts().startup;
    let show_microsoft = RwSignal::new(false);
    let busy = RwSignal::new(None::<String>);
    let notice = RwSignal::new(None::<Notice>);
    let change = move |name: String, restore: bool| {
        busy.set(Some(name.clone()));
        notice.set(None);
        spawn_local(async move {
            let args = ServiceSetArgs { name, restore };
            let answer: Result<ChangeOutcome, IpcError> =
                ipc::call(command::SERVICE_SET, &args).await;
            let said = match answer {
                Ok(ChangeOutcome::Done) => None,
                Ok(ChangeOutcome::Declined) => Some(Notice::Declined),
                Err(_) => Some(Notice::Failed),
            };
            // The page may be gone by the time the UAC prompt is answered
            if notice.try_set(said).is_none() {
                busy.set(None);
                overview.refetch();
            }
        });
    };
    let view_model = move || {
        let answer = overview.get();
        let answer = answer
            .as_ref()
            .map(|answer| answer.as_ref().map_err(|error| error.text(locale.get())));
        services_view(answer, show_microsoft.get(), locale.get())
    };
    view! {
        <section class="section" aria-labelledby="services-title">
            <h2 id="services-title">{move || texts().services_title}</h2>
            <p class="muted">{move || texts().services_hint}</p>
            {move || {
                notice
                    .get()
                    .map(|notice| {
                        let text = match notice {
                            Notice::Declined => texts().declined,
                            Notice::Failed => texts().failed,
                        };
                        view! { <p role="alert">{text}</p> }
                    })
            }}
            {move || match view_model() {
                ServicesView::Loading => view! { <Skeleton kind=SkeletonKind::Rows(5) /> }.into_any(),
                ServicesView::Error(message) => {
                    view! { <Failure message retry=locale.get().texts().common.retry on_retry=move || overview.refetch() /> }
                        .into_any()
                }
                ServicesView::Ready(ready) => {
                    view! {
                        <div class="toggles">
                            <span class="muted">{ready.summary}</span>
                            <button
                                type="button"
                                aria-pressed=move || show_microsoft.get().to_string()
                                on:click=move |_| show_microsoft.update(|shown| *shown = !*shown)
                            >
                                {ready.switch_label}
                            </button>
                        </div>
                        {if ready.is_empty {
                            view! { <Empty text=texts().services_empty icon=Icon::Startup /> }.into_any()
                        } else {
                            view! {
                                <div class="table-card">
                                    <table>
                                        <thead>
                                            <tr>
                                                <th scope="col">{move || texts().col_service}</th>
                                                <th scope="col">{move || texts().col_state}</th>
                                                <th scope="col">{move || texts().col_start}</th>
                                                <th scope="col">{move || texts().col_publisher}</th>
                                                <th scope="col">{move || texts().col_action}</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {ready
                                                .rows
                                                .into_iter()
                                                .map(|row| view! { <ServiceItem row busy change /> })
                                                .collect_view()}
                                        </tbody>
                                    </table>
                                </div>
                            }
                                .into_any()
                        }}
                    }
                        .into_any()
                }
            }}
        </section>
    }
}

#[component]
fn ServiceItem(
    row: ServiceRow,
    busy: RwSignal<Option<String>>,
    change: impl Fn(String, bool) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let name = row.name.clone();
    let is_busy = move || busy.get().is_some_and(|busy| busy == name);
    let button = move |label: String, restore: bool, target: String| {
        view! {
            <button
                type="button"
                class="row-action"
                disabled=move || busy.get().is_some()
                aria-busy=move || is_busy().to_string()
                on:click=move |_| change(target.clone(), restore)
            >
                {label}
            </button>
        }
        .into_any()
    };
    let action = match row.action {
        ServiceAction::Note(note) => view! { <span class="muted">{note}</span> }.into_any(),
        ServiceAction::ToManual(label) => button(label.to_owned(), false, row.name.clone()),
        ServiceAction::Restore(label) => button(label, true, row.name.clone()),
    };
    view! {
        <tr>
            <td>
                <div class="service-name">
                    <span class="row-title">{row.title}</span>
                    {row.description.map(|text| view! { <span class="muted">{text}</span> })}
                    {row.image.map(|image| view! { <span class="mono muted wrap">{image}</span> })}
                    <span class="mono muted">{row.name}</span>
                </div>
            </td>
            <td>
                <Tag tone=row.state.1>{row.state.0}</Tag>
            </td>
            <td>
                <div class="service-name">
                    <Tag tone=row.start.1>{row.start.0}</Tag>
                    {row.changed_note.map(|note| view! { <span class="muted">{note}</span> })}
                </div>
            </td>
            <td>
                <div class="service-name">
                    <span>{row.publisher}</span>
                    <Tag tone=row.signature.1>{row.signature.0}</Tag>
                </div>
            </td>
            <td>{action}</td>
        </tr>
    }
}

#[component]
fn Programs(
    groups: Vec<StartupGroupRows>,
    note: String,
    overview: Answer<StartupOverview>,
    locale: Signal<Locale>,
) -> impl IntoView {
    let texts = move || &locale.get().texts().startup;
    // The row whose change runs now: its button waits, the others stay free
    let busy = RwSignal::new(None::<String>);
    let notice = RwSignal::new(None::<Notice>);
    let change = move |row: &StartupRow, enable: bool| {
        let args = StartupSetArgs {
            source: row.source,
            name: row.name.clone(),
            enable,
        };
        busy.set(Some(row.key.clone()));
        notice.set(None);
        spawn_local(async move {
            let answer: Result<ChangeOutcome, IpcError> =
                ipc::call(command::STARTUP_SET, &args).await;
            let said = match answer {
                Ok(ChangeOutcome::Done) => None,
                Ok(ChangeOutcome::Declined) => Some(Notice::Declined),
                Err(_) => Some(Notice::Failed),
            };
            // The page may be gone by the time the UAC prompt is answered
            if notice.try_set(said).is_none() {
                busy.set(None);
                overview.refetch();
            }
        });
    };
    view! {
        <section class="section" aria-labelledby="startup-title">
            <h2 id="startup-title">{move || texts().list_title}</h2>
            <p class="muted">{move || texts().hint}</p>
            <p class="muted">{note}</p>
            {move || {
                notice
                    .get()
                    .map(|notice| {
                        let text = match notice {
                            Notice::Declined => texts().declined,
                            Notice::Failed => texts().failed,
                        };
                        view! { <p role="alert">{text}</p> }
                    })
            }}
            <div class="startup-groups">
                {groups
                    .into_iter()
                    .map(|group| {
                        let count = group.rows.len();
                        view! {
                            <section class="card startup-group" aria-label=group.title>
                                <h3 class="startup-group-title">
                                    {group.title} <span class="muted">{count}</span>
                                </h3>
                                <ul class="rows">
                                    {group
                                        .rows
                                        .into_iter()
                                        .map(|row| program_item(row, busy, change))
                                        .collect_view()}
                                </ul>
                            </section>
                        }
                    })
                    .collect_view()}
            </div>
        </section>
    }
}

fn program_item(
    row: StartupRow,
    busy: RwSignal<Option<String>>,
    change: impl Fn(&StartupRow, bool) + Copy + 'static,
) -> impl IntoView {
    let action = match row.action.clone() {
        RowAction::Protected(reason) => view! { <span class="muted">{reason}</span> }.into_any(),
        RowAction::Toggle {
            enable,
            label,
            admin_note,
        } => {
            let key = row.key.clone();
            let target = row.clone();
            let is_busy = move || busy.get().is_some_and(|busy| busy == key);
            view! {
                <div class="row-tags">
                    <button
                        type="button"
                        disabled=move || busy.get().is_some()
                        aria-busy=move || is_busy().to_string()
                        on:click=move |_| change(&target, enable)
                    >
                        {label}
                    </button>
                    {admin_note.map(|note| view! { <span class="muted">{note}</span> })}
                </div>
            }
            .into_any()
        }
    };
    view! {
        <li class="row">
            <div class="row-main">
                <span class="row-title">{row.title}</span>
                <Tag tone=row.state.1>{row.state.0}</Tag>
            </div>
            <span>{row.publisher}</span>
            <span class="mono muted wrap">{row.command}</span>
            <div class="row-tags">
                {row.impact.map(|(word, tone)| view! { <Tag tone>{word}</Tag> })}
                <Tag tone=row.signature.1>{row.signature.0}</Tag>
                <span class="muted">{row.place}</span>
            </div>
            {row.impact_detail.map(|detail| view! { <span class="mono muted">{detail}</span> })}
            {row.off_since.map(|since| view! { <span class="muted">{since}</span> })}
            {action}
        </li>
    }
}
