//! The network screen: figure cards (the internet and the gateway with their latency of the day, the speed test, the
//! link), a card per adapter and a card per device. The panel measures every five minutes by itself; "Measure now"
//! adds a sample, the speed test runs only on its button and is polled once a second while it runs.

use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use vitals_ipc::{DevicesOverview, NetworkOverview, SpeedStatus, command};

use super::chart::AreaChartFigure;
use super::icons::Icon;
use super::widgets::{Empty, Eyebrow, Failure, Skeleton, SkeletonKind, Tag};
use crate::i18n::Locale;
use crate::ipc::{self, IpcError};
use crate::preferences::PreferencesStore;
use crate::views::disks::Tone;
use crate::views::network::{
    AdapterRow, NetworkCards, NetworkView, ProbeCard, RecentRow, Stat, devices_view, network_view,
    speed_line,
};

const STATUS_POLL: Duration = Duration::from_secs(1);
/// The screen reads the samples again as often as the panel takes them
const REFRESH: Duration = Duration::from_secs(5 * 60);

type Answer<T> = LocalResource<Result<T, IpcError>>;

fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

fn is_testing(status: Answer<SpeedStatus>) -> bool {
    status
        .get()
        .and_then(Result::ok)
        .is_some_and(|status| status.is_running)
}

/// Polls the speed test once a second while it runs.
fn watch_speed(status: Answer<SpeedStatus>) {
    let was_running = StoredValue::new(false);
    Effect::new(move |_| was_running.set_value(is_testing(status)));
    if let Ok(poll) = set_interval_with_handle(
        move || {
            if was_running.get_value() {
                status.refetch();
            }
        },
        STATUS_POLL,
    ) {
        on_cleanup(move || poll.clear());
    }
}

#[component]
pub fn NetworkPage() -> impl IntoView {
    let store = PreferencesStore::get();
    let locale = move || store.locale();
    let overview = LocalResource::new(|| async {
        ipc::call::<NetworkOverview, _>(command::NETWORK_OVERVIEW, &()).await
    });
    let speed = LocalResource::new(|| async {
        ipc::call::<SpeedStatus, _>(command::SPEED_TEST_STATUS, &()).await
    });
    watch_speed(speed);
    if let Ok(refresh) = set_interval_with_handle(move || overview.refetch(), REFRESH) {
        on_cleanup(move || refresh.clear());
    }
    // A measurement now answers with the whole overview, which replaces the one shown
    let measured = RwSignal::new(None::<Result<NetworkOverview, IpcError>>);
    let is_measuring = RwSignal::new(false);
    let measure = move || {
        is_measuring.set(true);
        spawn_local(async move {
            let answer = ipc::call::<NetworkOverview, _>(command::NETWORK_PROBE, &()).await;
            // The page may be gone by the time the pings end
            if measured.try_set(Some(answer)).is_none() {
                is_measuring.set(false);
            }
        });
    };
    let view_model = move || {
        let answer = measured.get().or_else(|| overview.get());
        let answer = answer
            .as_ref()
            .map(|answer| answer.as_ref().map_err(|error| error.text(locale())));
        let speed = speed.get().and_then(Result::ok);
        network_view(answer, speed.as_ref(), now(), locale())
    };

    view! {
        <main class="page">
            <header class="page-header">
                <div class="page-heading">
                    <Eyebrow>{move || locale().texts().network.eyebrow}</Eyebrow>
                    <h1>{move || locale().texts().network.title}</h1>
                    <div class="scan">
                        <button
                            type="button"
                            disabled=move || is_measuring.get()
                            aria-busy=move || is_measuring.get().to_string()
                            on:click=move |_| measure()
                        >
                            {move || locale().texts().network.measure}
                        </button>
                    </div>
                </div>
            </header>
            {move || {
                measured
                    .get()
                    .is_some_and(|answer| answer.is_err())
                    .then(|| view! { <p role="alert">{locale().texts().network.measure_failed}</p> })
            }}
            {move || match view_model() {
                NetworkView::Loading => view! { <Skeleton kind=SkeletonKind::Tiles(4) /> }.into_any(),
                NetworkView::Error(message) => {
                    view! { <Failure message retry=locale().texts().common.retry on_retry=move || overview.refetch() /> }
                        .into_any()
                }
                NetworkView::Empty => {
                    view! { <Empty text=locale().texts().network.no_adapters icon=Icon::Network /> }
                        .into_any()
                }
                NetworkView::Ready(cards) => {
                    view! { <Ready cards=*cards speed locale=Signal::derive(locale) /> }.into_any()
                }
            }}
        </main>
    }
}

#[component]
fn Ready(cards: NetworkCards, speed: Answer<SpeedStatus>, locale: Signal<Locale>) -> impl IntoView {
    let NetworkCards {
        internet,
        gateway,
        speed: speed_stat,
        link,
        recent,
        adapters,
    } = cards;
    let texts = move || &locale.get().texts().network;
    let internet_label = internet.stat.label.clone();
    view! {
        <p class="muted">{move || texts().chart_hint}</p>
        <ul class="network-cards">
            <li><ProbeFigure card=internet locale=locale.get() /></li>
            <li><ProbeFigure card=gateway locale=locale.get() /></li>
            <li><SpeedCard stat=speed_stat status=speed locale /></li>
            <li><LinkCard stat=link /></li>
        </ul>
        <Recent rows=recent internet=internet_label locale=locale.get() />
        <Adapters rows=adapters locale=locale.get() />
        <Devices locale />
    }
}

/// A counter of a card: the value, and what stands under it
#[component]
fn Reading(stat: Stat) -> impl IntoView {
    view! {
        <span class="stat-value">{stat.value}</span>
        {stat.hint.map(|hint| view! { <span class="muted">{hint}</span> })}
    }
}

/// The internet or the gateway: the last burst and the latency of the day
#[component]
fn ProbeFigure(card: ProbeCard, locale: Locale) -> impl IntoView {
    let ProbeCard { stat, chart } = card;
    let tone = stat.tone.map(Tone::code);
    view! {
        <article class="card network-card" data-tone=tone>
            <h2 class="network-card-title">{stat.label.clone()}</h2>
            <Reading stat />
            {chart.map(|chart| view! { <AreaChartFigure chart label=locale.texts().network.chart_title /> })}
        </article>
    }
}

#[component]
fn LinkCard(stat: Stat) -> impl IntoView {
    let title = stat.label.clone();
    view! {
        <article class="card network-card">
            <h2 class="network-card-title">{title}</h2>
            <Reading stat />
        </article>
    }
}

/// The last speed test and the button that runs the next one
#[component]
fn SpeedCard(stat: Stat, status: Answer<SpeedStatus>, locale: Signal<Locale>) -> impl IntoView {
    let texts = move || &locale.get().texts().network;
    let failed = RwSignal::new(false);
    let start = move || {
        failed.set(false);
        spawn_local(async move {
            let answer: Result<bool, IpcError> = ipc::call(command::SPEED_TEST_START, &()).await;
            if failed.try_set(answer.is_err()).is_none() {
                status.refetch();
            }
        });
    };
    let title = stat.label.clone();
    view! {
        <article class="card network-card">
            <h2 class="network-card-title">{title}</h2>
            <Reading stat />
            <p class="muted">{move || texts().speed_hint}</p>
            {move || {
                let busy = is_testing(status);
                view! {
                    <button type="button" disabled=busy aria-busy=busy.to_string() on:click=move |_| start()>
                        {if busy { texts().speed_running } else { texts().speed_start }}
                    </button>
                }
            }}
            {move || match status.get() {
                Some(Err(error)) => {
                    Some(
                        view! {
                            <Failure
                                message=error.text(locale.get())
                                retry=locale.get().texts().common.retry
                                on_retry=move || status.refetch()
                            />
                        }
                            .into_any(),
                    )
                }
                Some(Ok(status)) if !status.is_running => {
                    speed_line(&status, locale.get())
                        .map(|(text, tone)| {
                            view! { <p role="status" class="mode-line" data-tone=tone.code()>{text}</p> }
                                .into_any()
                        })
                }
                _ => None,
            }}
            {move || failed.get().then(|| view! { <p role="alert">{texts().speed_start_failed}</p> })}
        </article>
    }
}

/// The last measurements: the text alternative of the two charts
#[component]
fn Recent(rows: Vec<RecentRow>, internet: String, locale: Locale) -> impl IntoView {
    let texts = &locale.texts().network;
    if rows.is_empty() {
        return view! { <p class="muted">{texts.no_samples}</p> }.into_any();
    }
    view! {
        <details class="chart-table">
            <summary>{texts.recent_title}</summary>
            <div class="table-card">
                <table>
                    <thead>
                        <tr>
                            <th scope="col">{texts.time}</th>
                            <th scope="col">{texts.router}</th>
                            <th scope="col">{internet}</th>
                            <th scope="col">{texts.loss}</th>
                        </tr>
                    </thead>
                    <tbody>
                        {rows
                            .into_iter()
                            .map(|row| {
                                view! {
                                    <tr>
                                        <td>{row.time}</td>
                                        <td>{row.gateway}</td>
                                        <td>{row.internet}</td>
                                        <td>{row.loss}</td>
                                    </tr>
                                }
                            })
                            .collect_view()}
                    </tbody>
                </table>
            </div>
        </details>
    }
    .into_any()
}

fn is_scanning(devices: Answer<DevicesOverview>) -> bool {
    devices
        .get()
        .and_then(Result::ok)
        .is_some_and(|overview| overview.is_scanning)
}

#[component]
fn Devices(locale: Signal<Locale>) -> impl IntoView {
    let texts = move || &locale.get().texts().network;
    let devices = LocalResource::new(|| async {
        ipc::call::<DevicesOverview, _>(command::DEVICES_OVERVIEW, &()).await
    });
    // While a scan runs, the list is read again every second until it ends
    let was_scanning = StoredValue::new(false);
    Effect::new(move |_| was_scanning.set_value(is_scanning(devices)));
    if let Ok(poll) = set_interval_with_handle(
        move || {
            if was_scanning.get_value() {
                devices.refetch();
            }
        },
        STATUS_POLL,
    ) {
        on_cleanup(move || poll.clear());
    }
    let failed = RwSignal::new(false);
    let scan = move || {
        failed.set(false);
        spawn_local(async move {
            let answer: Result<bool, IpcError> = ipc::call(command::DEVICES_SCAN, &()).await;
            if failed.try_set(answer.is_err()).is_none() {
                devices.refetch();
            }
        });
    };
    view! {
        <section class="section" aria-labelledby="devices-title">
            <h2 id="devices-title">{move || texts().devices_title}</h2>
            <p class="muted">{move || texts().devices_hint}</p>
            {move || failed.get().then(|| view! { <p role="alert">{texts().devices_failed}</p> })}
            {move || match devices.get() {
                None => view! { <Skeleton kind=SkeletonKind::Tiles(3) /> }.into_any(),
                Some(Err(error)) => {
                    view! { <Failure message=error.text(locale.get()) retry=texts().devices_scan on_retry=move || devices.refetch() /> }
                        .into_any()
                }
                Some(Ok(overview)) => {
                    let ready = devices_view(&overview, locale.get());
                    let busy = ready.is_scanning;
                    view! {
                        <div class="network-toolbar">
                            <button type="button" disabled=busy aria-busy=busy.to_string() on:click=move |_| scan()>
                                {if busy { texts().devices_scanning } else { texts().devices_scan }}
                            </button>
                            <p class="muted" role="status">{ready.summary} " · " {ready.last_scan}</p>
                        </div>
                        <ul class="network-cards">
                            {ready
                                .cards
                                .into_iter()
                                .map(|device| {
                                    view! {
                                        <li class="card network-card">
                                            <h3 class="network-card-title">{device.title}</h3>
                                            {device.maker.map(|maker| view! { <span class="muted">{maker}</span> })}
                                            <span class="mono">{device.ip}</span>
                                            <span class="mono muted wrap">{device.mac}</span>
                                            {device.mac_note.map(|note| view! { <span class="muted">{note}</span> })}
                                            <div class="row-tags">
                                                {device
                                                    .role
                                                    .map(|role| view! { <Tag tone=Tone::Accent>{role}</Tag> })}
                                                {device
                                                    .pills
                                                    .into_iter()
                                                    .map(|(word, tone)| view! { <Tag tone>{word}</Tag> })
                                                    .collect_view()}
                                            </div>
                                            <span class="muted">{device.seen}</span>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                    }
                        .into_any()
                }
            }}
        </section>
    }
}

#[component]
fn Adapters(rows: Vec<AdapterRow>, locale: Locale) -> impl IntoView {
    let texts = &locale.texts().network;
    if rows.is_empty() {
        return view! {
            <section class="section" aria-labelledby="adapters-title">
                <h2 id="adapters-title">{texts.adapters_title}</h2>
                <p class="muted">{texts.no_adapters}</p>
            </section>
        }
        .into_any();
    }
    view! {
        <section class="section" aria-labelledby="adapters-title">
            <h2 id="adapters-title">{texts.adapters_title}</h2>
            <ul class="network-cards">
                {rows
                    .into_iter()
                    .map(|row| {
                        view! {
                            <li class="card network-card">
                                <h3 class="network-card-title">{row.name}</h3>
                                <span class="muted">{row.description}</span>
                                {row.link.map(|link| view! { <span class="stat-value">{link}</span> })}
                                <div class="row-tags">
                                    <Tag tone=Tone::Accent>{row.kind}</Tag>
                                </div>
                                <span class="mono muted wrap">{row.addresses}</span>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </section>
    }
    .into_any()
}
