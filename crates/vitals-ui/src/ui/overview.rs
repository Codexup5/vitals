//! The overview screen: the first screen of the window, one tile per module. Each tile has its own resource, so a slow
//! or failed command holds back only its tile. The sensors tile reads the stored samples of the collector and reads
//! them again every minute while the screen is open.
//!
//! The tiles are keyed and each one reads its own memo, so a refetch redraws the words of one tile and the links keep
//! the focus.

use std::time::Duration;

use leptos::prelude::*;
use leptos_router::components::A;
use serde::de::DeserializeOwned;
use vitals_ipc::{
    DisksOverview, HealthOverview, HealthOverviewArgs, NetworkOverview, OptimizeOverview,
    RunnersOverview, SensorPoint, SensorsHistoryArgs, StartupOverview, UpdatesStatus, command,
};

use super::icons::{Glyph, Icon, icon_of};
use super::widgets::{Empty, Failure, Skeleton, SkeletonKind, Tag};
use crate::i18n::Locale;
use crate::ipc::{self, IpcError};
use crate::modules::Module;
use crate::preferences::PreferencesStore;
use crate::views::overview::{
    OverviewView, TileView, disks_tile, errors_tile, network_tile, optimize_tile, overview_view,
    runners_tile, sensors_tile, startup_tile, updates_tile,
};

/// How often the sensors tile reads the stored samples again; the collector adds one every five minutes. The tile never
/// asks the live sampler: the overview stays open idle, and every live sample starts `nvidia-smi`
/// (`docs/perf-baseline.md`).
const SENSORS_REFRESH: Duration = Duration::from_secs(60);
/// When the sensors tile reads once more after the screen opens: on a fresh start the collector writes its first
/// sample about a second after the window shows
const SENSORS_FIRST_REFRESH: Duration = Duration::from_secs(5);
/// The hours of stored samples the sensors tile reads its latest one from
const SENSORS_HOURS: u32 = 1;
/// The days the errors tile counts
const ERRORS_DAYS: u32 = 30;
/// The volume the disks tile reads first
const SYSTEM_DRIVE: &str = "C";

type Answer<T> = LocalResource<Result<T, IpcError>>;

/// What the overview shows as a whole; the tiles stand apart from it
#[derive(Debug, Clone, PartialEq, Eq)]
enum Phase {
    Loading,
    Error(&'static str),
    Partial(String),
    Ready,
}

/// The answer of a resource as the tiles read it
fn read<T>(
    value: Option<&Result<T, IpcError>>,
    locale: Locale,
) -> Option<Result<&T, &'static str>> {
    value.map(|answer| answer.as_ref().map_err(|error| error.text(locale)))
}

/// A resource of the answer of a command that takes no arguments
fn fetch<T: DeserializeOwned + 'static>(command: &'static str) -> Answer<T> {
    LocalResource::new(move || async move { ipc::call(command, &()).await })
}

/// The stored samples of the sensors, read again every minute while the screen is open
fn stored_sensors() -> Answer<Vec<SensorPoint>> {
    let sensors: Answer<Vec<SensorPoint>> = LocalResource::new(|| async {
        let args = SensorsHistoryArgs {
            hours: SENSORS_HOURS,
        };
        ipc::call(command::SENSORS_HISTORY, &args).await
    });
    if let Ok(refresh) = set_interval_with_handle(move || sensors.refetch(), SENSORS_REFRESH) {
        on_cleanup(move || refresh.clear());
    }
    if let Ok(first) = set_timeout_with_handle(move || sensors.refetch(), SENSORS_FIRST_REFRESH) {
        on_cleanup(move || first.clear());
    }
    sensors
}

/// The tile of a module in a screen, if the screen has one
fn tile_of(screen: &OverviewView, module: Module) -> Option<TileView> {
    match screen {
        OverviewView::Ready(tiles) | OverviewView::Partial { tiles, .. } => tiles
            .iter()
            .find(|card| card.module == module)
            .map(|card| card.view.clone()),
        OverviewView::Loading | OverviewView::Error(_) => None,
    }
}

#[component]
pub fn OverviewPage() -> impl IntoView {
    let store = PreferencesStore::get();
    let locale = move || store.locale();
    let errors: Answer<HealthOverview> = LocalResource::new(|| async {
        ipc::call(
            command::HEALTH_OVERVIEW,
            &HealthOverviewArgs { days: ERRORS_DAYS },
        )
        .await
    });
    let disks: Answer<DisksOverview> = fetch(command::DISKS_OVERVIEW);
    let runners: Answer<RunnersOverview> = fetch(command::RUNNERS_OVERVIEW);
    let sensors = stored_sensors();
    let startup: Answer<StartupOverview> = fetch(command::STARTUP_OVERVIEW);
    let updates: Answer<UpdatesStatus> = fetch(command::UPDATES_STATUS);
    let network: Answer<NetworkOverview> = fetch(command::NETWORK_OVERVIEW);
    let optimize: Answer<OptimizeOverview> = fetch(command::OPTIMIZE_OVERVIEW);
    let present: Answer<bool> = fetch(command::RUNNERS_PRESENT);

    let retry = move || {
        errors.refetch();
        disks.refetch();
        runners.refetch();
        sensors.refetch();
        startup.refetch();
        updates.refetch();
        network.refetch();
        optimize.refetch();
        present.refetch();
    };

    let screen = Memo::new(move |_| {
        let locale = locale();
        let (errors, disks, runners, sensors) =
            (errors.get(), disks.get(), runners.get(), sensors.get());
        let (startup, updates, network, optimize) =
            (startup.get(), updates.get(), network.get(), optimize.get());
        let tiles = Module::ALL
            .into_iter()
            .map(|module| {
                let tile = match module {
                    Module::Errors => errors_tile(read(errors.as_ref(), locale), locale),
                    Module::Disks => disks_tile(read(disks.as_ref(), locale), SYSTEM_DRIVE, locale),
                    Module::Runners => runners_tile(read(runners.as_ref(), locale), locale),
                    Module::Sensors => sensors_tile(
                        read(sensors.as_ref(), locale).map(|points| points.map(Vec::as_slice)),
                        chrono::Utc::now().timestamp(),
                        locale,
                    ),
                    Module::Startup => startup_tile(read(startup.as_ref(), locale), locale),
                    Module::Updates => updates_tile(read(updates.as_ref(), locale), locale),
                    Module::Network => network_tile(read(network.as_ref(), locale), locale),
                    Module::Optimize => optimize_tile(read(optimize.as_ref(), locale), locale),
                };
                (module, tile)
            })
            .collect();
        overview_view(tiles, present.get().and_then(Result::ok), locale)
    });
    let phase = Memo::new(move |_| match screen.get() {
        OverviewView::Loading => Phase::Loading,
        OverviewView::Error(message) => Phase::Error(message),
        OverviewView::Partial { message, .. } => Phase::Partial(message),
        OverviewView::Ready(_) => Phase::Ready,
    });
    let shown = Memo::new(move |_| match screen.get() {
        OverviewView::Ready(tiles) | OverviewView::Partial { tiles, .. } => {
            tiles.iter().map(|card| card.module).collect()
        }
        OverviewView::Loading | OverviewView::Error(_) => Vec::new(),
    });

    view! {
        <main class="page">
            <header class="page-heading">
                <h1>{move || locale().texts().overview.title}</h1>
            </header>
            {move || match phase.get() {
                Phase::Loading => {
                    view! { <Skeleton kind=SkeletonKind::Tiles(Module::ALL.len()) /> }.into_any()
                }
                Phase::Error(message) => {
                    view! { <Failure message retry=locale().texts().common.retry on_retry=retry /> }
                        .into_any()
                }
                Phase::Partial(message) => {
                    view! { <PartialBanner message retry /> }.into_any()
                }
                Phase::Ready => ().into_any(),
            }}
            <Show when=move || matches!(phase.get(), Phase::Partial(_) | Phase::Ready)>
                <ul class="tiles">
                    <For each=move || shown.get() key=|module| module.id() let(module)>
                        <li>
                            <Tile module screen />
                        </li>
                    </For>
                </ul>
            </Show>
        </main>
    }
}

/// The banner over the tiles that stand when some did not answer: how many, and one retry for all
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

/// A module as a link to its section: its glyph, title, reading, hint and the pill of its tone
#[component]
fn Tile(module: Module, screen: Memo<OverviewView>) -> impl IntoView {
    let store = PreferencesStore::get();
    let tile = Memo::new(move |_| tile_of(&screen.get(), module));
    let icon = icon_of(module.section());
    view! {
        <A href=module.section().path() attr:class="tile">
            {move || {
                let locale = store.locale();
                let texts = locale.texts();
                let body = match tile.get() {
                    None | Some(TileView::Loading) => {
                        view! { <span class="tile-placeholder" aria-busy="true"></span> }.into_any()
                    }
                    Some(TileView::Error(message)) => {
                        view! { <span class="tile-note">{message}</span> }.into_any()
                    }
                    Some(TileView::Empty) => {
                        view! { <Empty text=texts.common.missing icon /> }.into_any()
                    }
                    Some(TileView::Ready(ready)) => {
                        view! {
                            <span class="tile-reading">{ready.reading}</span>
                            <span class="muted">{ready.hint}</span>
                            {ready
                                .tone
                                .map(|(tone, word)| view! { <Tag tone>{word}</Tag> })}
                        }
                        .into_any()
                    }
                };
                view! {
                    <span class="tile-head">
                        <Glyph icon />
                        <span class="tile-title">{module.title(locale)}</span>
                    </span>
                    {body}
                }
            }}
        </A>
    }
}
