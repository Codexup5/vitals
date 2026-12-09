//! The sensors screen: a tile for each metric with its value now and its history over a span, polled every two seconds
//! while the screen is open, and the readings below. The span switch stands in the header, outside what the polling
//! redraws, so it keeps the focus.

use std::time::Duration;

use leptos::prelude::*;
use vitals_ipc::{SensorPoint, SensorsHistoryArgs, SensorsLive, command};

use super::icons::Icon;
use super::widgets::{Empty, Eyebrow, Failure, Skeleton, SkeletonKind};
use crate::i18n::Locale;
use crate::ipc::{self, IpcError};
use crate::preferences::PreferencesStore;
use crate::views::chart::{AreaChart, Series, area_path, line_path};
use crate::views::disks::Tone;
use crate::views::sensors::{
    History, ReadingTable, SensorTile, SensorsReady, SensorsView, Span, TILE_HEIGHT, TILE_WIDTH,
    sensors_view,
};

const LIVE_POLL: Duration = Duration::from_secs(2);
/// The history gains a sample every five minutes
const HISTORY_REFRESH: Duration = Duration::from_secs(5 * 60);

type Answer<T> = LocalResource<Result<T, IpcError>>;

fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

/// The page polls while it is open; the core samples only for a shown window (`commands::sensors`).
fn poll(live: Answer<SensorsLive>, history: Answer<Vec<SensorPoint>>, span: RwSignal<Span>) {
    if let Ok(poll) = set_interval_with_handle(move || live.refetch(), LIVE_POLL) {
        on_cleanup(move || poll.clear());
    }
    if let Ok(refresh) = set_interval_with_handle(
        move || {
            if span.get_untracked() != Span::Live {
                history.refetch();
            }
        },
        HISTORY_REFRESH,
    ) {
        on_cleanup(move || refresh.clear());
    }
}

#[component]
pub fn SensorsPage() -> impl IntoView {
    let store = PreferencesStore::get();
    let locale = move || store.locale();
    let span = RwSignal::new(Span::Live);
    let live = LocalResource::new(|| async {
        ipc::call::<SensorsLive, _>(command::SENSORS_LIVE, &()).await
    });
    let history = LocalResource::new(move || {
        let hours = span.get().hours();
        async move {
            match hours {
                None => Ok(Vec::new()),
                Some(hours) => {
                    ipc::call::<Vec<SensorPoint>, _>(
                        command::SENSORS_HISTORY,
                        &SensorsHistoryArgs { hours },
                    )
                    .await
                }
            }
        }
    });
    poll(live, history, span);
    let view_model = move || {
        let live = live.get();
        let live = live
            .as_ref()
            .map(|answer| answer.as_ref().map_err(|error| error.text(locale())));
        let history = history.get();
        let history = history.as_ref().map(|answer| {
            answer
                .as_ref()
                .map(Vec::as_slice)
                .map_err(|error| error.text(locale()))
        });
        sensors_view(live, history, span.get(), now(), locale())
    };

    view! {
        <main class="page">
            <header class="page-header">
                <div class="page-heading">
                    <Eyebrow>{move || locale().texts().sensors.eyebrow}</Eyebrow>
                    <h1>{move || locale().texts().sensors.title}</h1>
                </div>
                <Switches span />
            </header>
            {move || match view_model() {
                SensorsView::Loading => view! { <Skeleton kind=SkeletonKind::Tiles(7) /> }.into_any(),
                SensorsView::Error(message) => {
                    view! { <Failure message retry=locale().texts().common.retry on_retry=move || live.refetch() /> }
                        .into_any()
                }
                SensorsView::Empty => view! { <Empty text=locale().texts().sensors.empty icon=Icon::Sensors /> }.into_any(),
                SensorsView::Ready(ready) => {
                    view! {
                        <Ready ready span=span.get() locale=locale() on_retry=move || history.refetch() />
                    }
                        .into_any()
                }
            }}
        </main>
    }
}

/// Over what span the tiles draw: a local choice of this screen.
#[component]
fn Switches(span: RwSignal<Span>) -> impl IntoView {
    let store = PreferencesStore::get();
    let locale = move || store.locale();
    view! {
        <div class="switches">
            <div class="toggles" role="group" aria-label=move || locale().texts().sensors.spans_label>
                {Span::ALL
                    .into_iter()
                    .map(|choice| {
                        view! {
                            <button
                                type="button"
                                aria-pressed=move || (span.get() == choice).to_string()
                                on:click=move |_| span.set(choice)
                            >
                                {move || choice.label(locale())}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}

#[component]
fn Ready(
    ready: SensorsReady,
    span: Span,
    locale: Locale,
    on_retry: impl Fn() + 'static,
) -> impl IntoView {
    let texts = &locale.texts().sensors;
    let SensorsReady {
        tiles,
        tables,
        history,
        has_gpu,
        has_lhm,
    } = ready;
    let hint = if span == Span::Live {
        texts.chart_hint_live
    } else {
        texts.chart_hint_history
    };
    let none = if span == Span::Live {
        texts.no_points_live
    } else {
        texts.no_points_history
    };
    view! {
        {match history {
            History::Failed(message) => {
                Some(view! { <Failure message retry=locale.texts().common.retry on_retry /> })
            }
            History::Ready | History::Loading => None,
        }}
        <p class="muted">{hint}</p>
        <ul class="sensor-tiles">
            {tiles
                .tiles
                .into_iter()
                .map(|tile| view! { <li><Tile tile history none /></li> })
                .collect_view()}
            {tiles.fans.map(|fans| view! { <li class="sensor-tile"><ReadingCard table=fans /></li> })}
        </ul>
        <Readings tables has_gpu has_lhm locale />
    }
}

/// A metric: its name, its value now and its history over the span
#[component]
fn Tile(tile: SensorTile, history: History, none: &'static str) -> impl IntoView {
    let SensorTile {
        title,
        value,
        tone,
        chart,
    } = tile;
    let figure = match (history, chart) {
        (_, Some(chart)) => view! { <TileChart chart label=title /> }.into_any(),
        (History::Loading, None) => {
            view! { <div class="tile-chart-wait" aria-busy="true"></div> }.into_any()
        }
        (History::Ready, None) => view! { <p class="muted tile-chart-none">{none}</p> }.into_any(),
        (History::Failed(_), None) => ().into_any(),
    };
    view! {
        <div class="sensor-tile" data-tone=tone.map(Tone::code)>
            <h2 class="sensor-title">{title}</h2>
            <span class="sensor-value">{value}</span>
            {figure}
        </div>
    }
}

/// A lone measurement has no line to show: it is a dot this big
const DOT_RADIUS: f64 = 2.5;

/// A series: for each unbroken stretch the area first, so the line stands over it
fn series_view(series: Series) -> impl IntoView {
    let Series {
        kind, stretches, ..
    } = series;
    stretches
        .into_iter()
        .filter_map(|stretch| {
            if let [(x, y)] = stretch.as_slice() {
                return Some(
                    view! { <circle class=format!("dot-{kind}") cx=*x cy=*y r=DOT_RADIUS /> }
                        .into_any(),
                );
            }
            let line = line_path(&stretch);
            (!line.is_empty()).then(|| {
                let area = area_path(&stretch, TILE_HEIGHT);
                view! {
                    <path class=format!("area-{kind}") d=area />
                    <path class=format!("line-{kind}") d=line />
                }
                .into_any()
            })
        })
        .collect_view()
}

/// The history of a tile: the area chart on the tile's own small plot, no ticks, a title over each measurement
#[component]
fn TileChart(chart: AreaChart, label: &'static str) -> impl IntoView {
    let AreaChart { series, hits, .. } = chart;
    view! {
        <svg
            class="plot tile-plot"
            viewBox=format!("0 0 {TILE_WIDTH} {TILE_HEIGHT}")
            preserveAspectRatio="none"
            role="img"
            aria-label=label
        >
            {series.into_iter().map(series_view).collect_view()}
            {hits
                .into_iter()
                .map(|point| {
                    view! {
                        <rect class="chart-hit" x=point.x y="0" width=point.width height=TILE_HEIGHT>
                            <title>{point.title}</title>
                        </rect>
                    }
                })
                .collect_view()}
        </svg>
    }
}

#[component]
fn ReadingCard(table: ReadingTable) -> impl IntoView {
    view! {
        <div class="table-card">
            <table>
                <caption>{table.title}</caption>
                <tbody>
                    {table
                        .rows
                        .into_iter()
                        .map(|row| {
                            view! {
                                <tr>
                                    <th scope="row">{row.label}</th>
                                    <td class=if row.is_missing { "muted" } else { "mono" }>{row.value}</td>
                                </tr>
                            }
                        })
                        .collect_view()}
                </tbody>
            </table>
        </div>
    }
}

#[component]
fn Readings(
    tables: Vec<ReadingTable>,
    has_gpu: bool,
    has_lhm: bool,
    locale: Locale,
) -> impl IntoView {
    let texts = &locale.texts().sensors;
    view! {
        <section class="section" aria-labelledby="readings-title">
            <h2 id="readings-title">{texts.readings_title}</h2>
            <div class="readings">
                {tables
                    .into_iter()
                    .map(|table| view! { <ReadingCard table /> })
                    .collect_view()}
            </div>
            {if has_lhm {
                view! { <p class="muted">{texts.lhm_source}</p> }.into_any()
            } else {
                view! { <LhmSetup locale /> }.into_any()
            }}
            {(!has_gpu).then(|| view! { <p class="muted">{texts.no_gpu_note}</p> })}
        </section>
    }
}

/// How to turn on what needs a driver: the panel installs none, the user runs `LibreHardwareMonitor` and its server.
#[component]
fn LhmSetup(locale: Locale) -> impl IntoView {
    let texts = &locale.texts().sensors;
    view! {
        <div class="notice">
            <h3>{texts.lhm_setup_title}</h3>
            <p>{texts.lhm_setup_intro}</p>
            <ol class="lhm-steps">
                {texts.lhm_setup_steps.into_iter().map(|step| view! { <li>{step}</li> }).collect_view()}
            </ol>
            <p class="muted">{texts.lhm_setup_outro}</p>
        </div>
    }
}
