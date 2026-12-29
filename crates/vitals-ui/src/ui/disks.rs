//! The disks screen: the verdict with what can be freed, the two cleanup lists and their dialog, then the volumes, the
//! drives and the treemap of the home. The calls to the core are here; the blocks of `disks/` only draw. The scan runs
//! in the core; while it runs the screen asks how far it got once a second.

mod cleanup;
mod lists;
mod verdict;

use std::time::Duration;

use cleanup::CleanupDialog;
use leptos::prelude::*;
use leptos::task::spawn_local;
use lists::{Lists, RowWiring};
use verdict::VerdictBlock;
use vitals_ipc::{
    Candidate, Category, CleanupPreview, CleanupPreviewArgs, CleanupReport, CleanupRunArgs,
    DisksOverview, RevealPathArgs, ScanResult, ScanStatus, command,
};

use super::icons::Icon;
use super::widgets::{Empty, Failure, Skeleton, SkeletonKind, Tag};
use crate::i18n::Locale;
use crate::ipc::{self, IpcError};
use crate::preferences::PreferencesStore;
use crate::views::disks::cleanup::{CleanupStage, Question, outcome_of, question_of};
use crate::views::disks::lists::{CleanupLists, cleanup_lists};
use crate::views::disks::ticks::Ticks;
use crate::views::disks::verdict::{Deed, DisksVerdict, VerdictInput, verdict_of};
use crate::views::disks::{
    DisksView, DriveRow, LegendEntry, RING_RADIUS, Shown, TREEMAP_HEIGHT, TREEMAP_WIDTH, TileFill,
    TreemapMode, TreemapTile, VolumeRow, disks_view, scan_label, treemap,
};

const SYSTEM_DRIVE: &str = "C";
const SCAN_POLL: Duration = Duration::from_secs(1);

type Answer<T> = LocalResource<Result<T, IpcError>>;

fn is_running(status: Answer<ScanStatus>) -> bool {
    status
        .get()
        .and_then(Result::ok)
        .is_some_and(|status| status.is_running)
}

/// The status of the scan, polled once a second while it runs; when it turns from running to idle, the overview is
/// read again for the new result.
fn watch_scan(overview: Answer<DisksOverview>) -> Answer<ScanStatus> {
    let status = LocalResource::new(|| async {
        ipc::call::<ScanStatus, _>(command::SCAN_STATUS, &()).await
    });
    let was_running = StoredValue::new(false);
    Effect::new(move |_| {
        let running = is_running(status);
        if was_running.get_value() && !running {
            overview.refetch();
        }
        was_running.set_value(running);
    });
    if let Ok(poll) = set_interval_with_handle(
        move || {
            if was_running.get_value() {
                status.refetch();
            }
        },
        SCAN_POLL,
    ) {
        on_cleanup(move || poll.clear());
    }
    status
}

/// Asks the core to scan the home; the status is read again so the poll sees the scan run
fn start_scan(is_starting: RwSignal<bool>, failed: RwSignal<bool>, status: Answer<ScanStatus>) {
    is_starting.set(true);
    spawn_local(async move {
        let answer: Result<bool, IpcError> = ipc::call(command::SCAN_START, &()).await;
        // The page may be gone by the time the core answers: then there is nothing to update
        if failed.try_set(answer.is_err()).is_none() {
            is_starting.try_set(false);
            status.refetch();
        }
    });
}

/// Opens Explorer on a path of the last scan; a failure is shown under the lists
fn reveal_path(path: String, failed: RwSignal<bool>) {
    spawn_local(async move {
        let answer: Result<(), IpcError> =
            ipc::call(command::REVEAL_PATH, &RevealPathArgs { path }).await;
        // The page may be gone by the time Explorer answers
        failed.try_set(answer.is_err());
    });
}

/// Asks the core what a run over the ticked ids would delete; nothing is deleted by it. The answer is the question of
/// the dialog.
fn preview_cleanup(
    ids: Vec<String>,
    candidates: Vec<Candidate>,
    stage: RwSignal<CleanupStage>,
    locale: Signal<Locale>,
) {
    stage.set(CleanupStage::Preparing);
    spawn_local(async move {
        let answer: Result<CleanupPreview, IpcError> = ipc::call_within(
            command::CLEANUP_PREVIEW,
            &CleanupPreviewArgs { ids },
            ipc::UAC_DEADLINE_MS,
        )
        .await;
        // The page may be gone by the time the core answers: a disposed signal takes nothing
        let Some(locale) = locale.try_get_untracked() else {
            return;
        };
        stage.try_set(match answer {
            Ok(preview) => CleanupStage::Asking(question_of(&preview, &candidates, locale)),
            Err(_) => CleanupStage::PreviewFailed,
        });
    });
}

/// Runs the plan the dialog showed: the core is told its id and nothing else. What the run left of its items must not
/// tick itself again, so they are unticked, and the overview is read anew.
fn run_cleanup(
    question: Question,
    finished_at: Option<i64>,
    ticks: RwSignal<Ticks>,
    stage: RwSignal<CleanupStage>,
    locale: Signal<Locale>,
    overview: Answer<DisksOverview>,
) {
    stage.set(CleanupStage::Running);
    spawn_local(async move {
        let answer: Result<CleanupReport, IpcError> = ipc::call_within(
            command::CLEANUP_RUN,
            &CleanupRunArgs {
                plan_id: question.plan_id,
            },
            ipc::UAC_DEADLINE_MS,
        )
        .await;
        let Some(locale) = locale.try_get_untracked() else {
            return;
        };
        // A failed run may have deleted a part, so its items are unticked too
        if let Some(finished_at) = finished_at {
            ticks.try_update(|ticks| ticks.untick(finished_at, &question.ids));
        }
        stage.try_set(match answer {
            Ok(report) => CleanupStage::Done(outcome_of(&report, locale)),
            Err(_) => CleanupStage::RunFailed,
        });
        overview.refetch();
    });
}

/// The last scan of what the page shows
fn scan_of(shown: &Shown) -> Option<&ScanResult> {
    shown.overview.as_ref()?.scan.as_ref()
}

/// What the core last answered: a refresh that fails keeps the page and adds its error
fn last_shown(overview: Answer<DisksOverview>) -> Memo<Shown> {
    Memo::new(move |previous: Option<&Shown>| {
        let mut shown = previous.cloned().unwrap_or_default();
        if let Some(answer) = overview.get() {
            shown.take(answer);
        }
        shown
    })
}

/// The verdict over all that changes it; none before the first overview
fn watch_verdict(
    shown: Memo<Shown>,
    status: Answer<ScanStatus>,
    is_starting: RwSignal<bool>,
    ticks: RwSignal<Ticks>,
    stage: RwSignal<CleanupStage>,
    locale: Signal<Locale>,
) -> Memo<Option<DisksVerdict>> {
    Memo::new(move |_| {
        let status = status.get().and_then(Result::ok);
        let locale = locale.get();
        shown.with(|shown| {
            let overview = shown.overview.as_ref()?;
            Some(ticks.with(|ticks| {
                stage.with(|stage| {
                    let input = VerdictInput {
                        overview,
                        status: status.as_ref(),
                        ticks,
                        stage,
                        is_starting: is_starting.get(),
                    };
                    verdict_of(&input, locale)
                })
            }))
        })
    })
}

#[component]
pub fn DisksPage() -> impl IntoView {
    let store = PreferencesStore::get();
    let locale = Signal::derive(move || store.locale());
    let overview = LocalResource::new(|| async {
        ipc::call::<DisksOverview, _>(command::DISKS_OVERVIEW, &()).await
    });
    let shown = last_shown(overview);
    let status = watch_scan(overview);
    let is_starting = RwSignal::new(false);
    let scan_busy = Signal::derive(move || is_running(status) || is_starting.get());
    let scan_failed = RwSignal::new(false);
    let reveal_failed = RwSignal::new(false);
    let mode = RwSignal::new(TreemapMode::Category);
    let ticks = RwSignal::new(Ticks::default());
    let stage = RwSignal::new(CleanupStage::Idle);

    let has_overview = Memo::new(move |_| shown.with(|shown| shown.overview.is_some()));
    let finished_at =
        Memo::new(move |_| shown.with(|shown| scan_of(shown).map(|scan| scan.finished_at)));
    let lists = Memo::new(move |_| {
        let locale = locale.get();
        shown.with(|shown| scan_of(shown).map(|scan| cleanup_lists(&scan.candidates, locale)))
    });
    let ticked =
        Memo::new(move |_| shown.with(|shown| ticks.with(|ticks| ticks.ids(scan_of(shown)))));
    let verdict = watch_verdict(shown, status, is_starting, ticks, stage, locale);
    // A scan, a preview, the dialog or a cleanup is on: the ticks and the scan wait
    let locked = Signal::derive(move || {
        scan_busy.get()
            || stage.with(|stage| {
                matches!(
                    stage,
                    CleanupStage::Preparing | CleanupStage::Asking(_) | CleanupStage::Running
                )
            })
    });

    // A new scan ends what was said of the last run, and so does a tick
    let scan = move || {
        stage.set(CleanupStage::Idle);
        start_scan(is_starting, scan_failed, status);
    };
    let on_deed = Callback::new(move |deed: Deed| {
        let result = shown.with_untracked(|shown| scan_of(shown).cloned());
        match (deed, result) {
            (Deed::Scan, _) => scan(),
            (Deed::Clean, Some(result)) => {
                let ids = ticks.with_untracked(|ticks| ticks.ids(Some(&result)));
                preview_cleanup(ids, result.candidates, stage, locale);
            }
            (Deed::TickSafe, Some(result)) => {
                ticks.update(|ticks| ticks.tick_safe(&result));
                stage.set(CleanupStage::Idle);
            }
            (Deed::Clean | Deed::TickSafe, None) => {}
        }
    });
    let wiring = RowWiring {
        ticked,
        locked,
        on_tick: Callback::new(move |(id, is_ticked): (String, bool)| {
            if let Some(finished_at) = finished_at.get_untracked() {
                ticks.update(|ticks| ticks.set(finished_at, &id, is_ticked));
                stage.set(CleanupStage::Idle);
            }
        }),
        on_reveal: Callback::new(move |path: String| reveal_path(path, reveal_failed)),
    };
    let on_run = Callback::new(move |question: Question| {
        let finished_at = finished_at.get_untracked();
        run_cleanup(question, finished_at, ticks, stage, locale, overview);
    });

    view! {
        <main class="page disks">
            <Heading shown lists locked scan_busy on_scan=scan locale />
            <Unread shown has_overview scan_failed on_retry=move || overview.refetch() locale />
            <Show when=move || has_overview.get()>
                <VerdictBlock verdict on_deed />
                <Lists lists wiring reveal_failed locale />
                <Surroundings shown mode scan_busy on_scan=scan locale />
            </Show>
            <CleanupDialog stage on_run locale />
        </main>
    }
}

/// The title with the time of the scan; "Scan again" stands here only while a list has items: without them the button
/// of the verdict scans
#[component]
fn Heading(
    shown: Memo<Shown>,
    lists: Memo<Option<CleanupLists>>,
    locked: Signal<bool>,
    scan_busy: Signal<bool>,
    on_scan: impl Fn() + Copy + Send + Sync + 'static,
    locale: Signal<Locale>,
) -> impl IntoView {
    let scanned = Memo::new(move |_| {
        let locale = locale.get();
        shown
            .with(|shown| scan_of(shown).map(|_| scan_label(shown.overview.as_ref(), None, locale)))
    });
    let has_items = Memo::new(move |_| {
        lists.with(|lists| {
            lists
                .as_ref()
                .is_some_and(|lists| !lists.safe.is_empty() || !lists.review.rows.is_empty())
        })
    });
    view! {
        <header class="disks-head">
            <h1>{move || locale.get().texts().disks.title}</h1>
            {move || scanned.get().map(|scanned| view! { <p class="muted">{scanned}</p> })}
            <Show when=move || has_items.get()>
                <button
                    type="button"
                    disabled=move || locked.get()
                    aria-busy=move || scan_busy.get().to_string()
                    on:click=move |_| on_scan()
                >
                    {move || locale.get().texts().disks.scan_again}
                </button>
            </Show>
        </header>
    }
}

/// What the page has no answer for: a scan that did not start, an overview that failed or is still on its way
#[component]
fn Unread(
    shown: Memo<Shown>,
    has_overview: Memo<bool>,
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
        {move || {
            (!has_overview.get() && failed.get().is_none())
                .then(|| {
                    view! {
                        <Skeleton kind=SkeletonKind::Block />
                        <Skeleton kind=SkeletonKind::Rows(3) />
                    }
                })
        }}
    }
}

/// The volumes, the drives and the treemap of the home
#[component]
fn Surroundings(
    shown: Memo<Shown>,
    mode: RwSignal<TreemapMode>,
    scan_busy: Signal<bool>,
    on_scan: impl Fn() + Copy + Send + Sync + 'static,
    locale: Signal<Locale>,
) -> impl IntoView {
    move || {
        let locale = locale.get();
        let answer = shown.with(|shown| shown.overview.clone().map(Ok));
        match disks_view(answer.as_ref(), None, SYSTEM_DRIVE, locale) {
            DisksView::Ready {
                volumes,
                drives,
                scan_label,
                ..
            } => view! {
                <Hardware volumes drives locale />
                <HomeScan shown mode description=scan_label scan_busy on_scan locale />
            }
            .into_any(),
            DisksView::Empty => {
                view! { <Empty text=locale.texts().disks.empty icon=Icon::Disks /> }.into_any()
            }
            DisksView::Loading | DisksView::Error(_) => ().into_any(),
        }
    }
}

/// The treemap of the home; before the first scan the rings still stand and the empty treemap offers the scan
#[component]
fn HomeScan(
    shown: Memo<Shown>,
    mode: RwSignal<TreemapMode>,
    description: String,
    scan_busy: Signal<bool>,
    on_scan: impl Fn() + Copy + Send + Sync + 'static,
    locale: Locale,
) -> impl IntoView {
    let texts = &locale.texts().disks;
    move || {
        let shown = shown.get();
        let Some(scan) = scan_of(&shown) else {
            return view! {
                <section class="section" aria-labelledby="treemap-title">
                    <h2 id="treemap-title">{texts.treemap_title}</h2>
                    <div class="card scan-empty">
                        <Empty text=texts.scan_never icon=Icon::Disks />
                        <button type="button" disabled=move || scan_busy.get() on:click=move |_| on_scan()>
                            {texts.scan_start}
                        </button>
                    </div>
                </section>
            }
            .into_any();
        };
        let map = treemap(&scan.tiles, &scan.candidates, mode.get(), locale);
        let description = description.clone();
        view! { <TreemapSection map_tiles=map.tiles legend=map.legend description mode locale /> }
            .into_any()
    }
}

#[component]
fn Hardware(volumes: Vec<VolumeRow>, drives: Vec<DriveRow>, locale: Locale) -> impl IntoView {
    let texts = &locale.texts().disks;
    view! {
        <section class="section" aria-labelledby="volumes-title">
            <h2 id="volumes-title">{texts.volumes_title}</h2>
            <ul class="rings">{volumes.into_iter().map(|volume| view! { <VolumeRing volume /> }).collect_view()}</ul>
        </section>

        <section class="section" aria-labelledby="drives-title">
            <h2 id="drives-title">{texts.drives_title}</h2>
            <div class="table-card">
                <table>
                    <thead>
                        <tr>
                            <th scope="col">{texts.drive_name}</th>
                            <th scope="col">{texts.drive_health}</th>
                            <th scope="col">{texts.drive_temperature}</th>
                            <th scope="col">{texts.drive_wear}</th>
                            <th scope="col">{texts.drive_hours}</th>
                        </tr>
                    </thead>
                    <tbody>
                        {drives
                            .into_iter()
                            .map(|drive| {
                                view! {
                                    <tr>
                                        <td>{drive.name}</td>
                                        <td>
                                            <Tag tone=drive.health_tone>{drive.health}</Tag>
                                        </td>
                                        <td class="mono">{drive.temperature}</td>
                                        <td class="mono">{drive.wear}</td>
                                        <td class="mono">{drive.hours}</td>
                                    </tr>
                                }
                            })
                            .collect_view()}
                    </tbody>
                </table>
            </div>
        </section>
    }
}

/// A volume as a ring: the arc is the used share, and the centre says it in words so it is never colour alone
#[component]
fn VolumeRing(volume: VolumeRow) -> impl IntoView {
    let ring = volume.ring;
    view! {
        <li class="card ring-card">
            <figure class="ring" role="img" aria-label=volume.label>
                <svg viewBox="0 0 100 100" aria-hidden="true">
                    <circle class="ring-track" cx="50" cy="50" r=RING_RADIUS stroke-width="10" fill="none"></circle>
                    <circle
                        class="ring-arc"
                        cx="50"
                        cy="50"
                        r=RING_RADIUS
                        stroke-width="10"
                        fill="none"
                        stroke-dasharray=format!("{:.3} {:.3}", ring.arc, ring.circumference)
                        transform="rotate(-90 50 50)"
                    ></circle>
                </svg>
                <figcaption class="ring-share">{volume.share}</figcaption>
            </figure>
            <span class="ring-name">{volume.name}</span>
            <span class="mono">{volume.used}</span>
            <span class="muted">{volume.free}</span>
        </li>
    }
}

#[component]
fn TreemapSection(
    map_tiles: Vec<TreemapTile>,
    legend: Vec<LegendEntry>,
    description: String,
    mode: RwSignal<TreemapMode>,
    locale: Locale,
) -> impl IntoView {
    let texts = &locale.texts().disks;
    view! {
        <section class="section" aria-labelledby="treemap-title">
            <header class="section-header">
                <h2 id="treemap-title">{texts.treemap_title}</h2>
                <div class="toggles" role="group" aria-label=texts.treemap_modes>
                    <button
                        type="button"
                        aria-pressed=move || (mode.get() == TreemapMode::Category).to_string()
                        on:click=move |_| mode.set(TreemapMode::Category)
                    >
                        {texts.by_category}
                    </button>
                    <button
                        type="button"
                        aria-pressed=move || (mode.get() == TreemapMode::Cleanup).to_string()
                        on:click=move |_| mode.set(TreemapMode::Cleanup)
                    >
                        {texts.by_cleanup}
                    </button>
                </div>
            </header>
            <figure class="treemap">
                <ul class="legend" aria-label=texts.legend>
                    {legend
                        .into_iter()
                        .map(|entry| {
                            view! {
                                <li>
                                    <svg class="swatch" viewBox="0 0 12 12" aria-hidden="true">
                                        <rect width="12" height="12" rx="2" fill=pattern_of(entry.fill)></rect>
                                    </svg>
                                    {entry.label}
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
                <svg
                    class="plot"
                    viewBox=format!("0 0 {TREEMAP_WIDTH} {TREEMAP_HEIGHT}")
                    role="img"
                    aria-label=texts.treemap_title
                >
                    <desc>{description}</desc>
                    <TileTextures />
                    {map_tiles
                        .into_iter()
                        .map(|tile| {
                            let rect = tile.rect;
                            view! {
                                <g>
                                    <title>{tile.title}</title>
                                    <rect
                                        x=rect.x + 1.0
                                        y=rect.y + 1.0
                                        width=(rect.width - 2.0).max(0.0)
                                        height=(rect.height - 2.0).max(0.0)
                                        rx="3"
                                        fill=pattern_of(tile.fill)
                                        class="tile"
                                    ></rect>
                                    {tile
                                        .label
                                        .map(|label| {
                                            view! {
                                                <rect
                                                    x=rect.x + 6.0
                                                    y=rect.y + 6.0
                                                    width=(rect.width - 12.0).min(220.0)
                                                    height="34"
                                                    rx="3"
                                                    class="tile-plate"
                                                ></rect>
                                                <text x=rect.x + 12.0 y=rect.y + 20.0 class="tile-label">
                                                    {label}
                                                </text>
                                                <text x=rect.x + 12.0 y=rect.y + 35.0 class="tile-size">
                                                    {tile.size.clone()}
                                                </text>
                                            }
                                        })}
                                </g>
                            }
                        })
                        .collect_view()}
                </svg>
            </figure>
        </section>
    }
}

#[derive(Debug, Clone, Copy)]
enum Texture {
    Solid,
    Diagonal,
    Antidiagonal,
    Dots,
    Horizontal,
    Vertical,
    Cross,
}

/// Colour and texture together: a category never reads by colour alone (the brief, §1 p.4).
const LOOKS: [(&str, &str, Texture); 11] = [
    ("documentsMedia", "fill-documents", Texture::Solid),
    ("devTools", "fill-dev-tools", Texture::Diagonal),
    ("codeProjects", "fill-code", Texture::Dots),
    ("sdks", "fill-sdks", Texture::Antidiagonal),
    ("aiModels", "fill-ai", Texture::Cross),
    ("packageCaches", "fill-caches", Texture::Horizontal),
    ("system", "fill-system", Texture::Vertical),
    ("other", "fill-other", Texture::Solid),
    ("safe", "fill-code", Texture::Dots),
    ("review", "fill-caches", Texture::Horizontal),
    ("none", "fill-other", Texture::Solid),
];

fn id_of(fill: TileFill) -> &'static str {
    match fill {
        TileFill::Category(category) => match category {
            Category::DocumentsMedia => "documentsMedia",
            Category::DevTools => "devTools",
            Category::CodeProjects => "codeProjects",
            Category::Sdks => "sdks",
            Category::AiModels => "aiModels",
            Category::PackageCaches => "packageCaches",
            Category::System => "system",
            Category::Other => "other",
        },
        TileFill::Safe => "safe",
        TileFill::Review => "review",
        TileFill::Nothing => "none",
    }
}

fn pattern_of(fill: TileFill) -> String {
    format!("url(#vitals-tile-{})", id_of(fill))
}

#[component]
fn TileTextures() -> impl IntoView {
    view! {
        <defs>
            {LOOKS
                .iter()
                .map(|(id, class, texture)| {
                    let transform = match texture {
                        Texture::Diagonal => Some("rotate(45)"),
                        Texture::Antidiagonal => Some("rotate(-45)"),
                        _ => None,
                    };
                    let mark = match texture {
                        Texture::Solid => ().into_any(),
                        Texture::Dots => view! { <circle cx="4" cy="4" r="1.3" class="tile-mark"></circle> }.into_any(),
                        Texture::Horizontal => view! { <rect width="8" height="2" class="tile-mark"></rect> }.into_any(),
                        Texture::Vertical => view! { <rect width="2" height="8" class="tile-mark"></rect> }.into_any(),
                        Texture::Diagonal | Texture::Antidiagonal => {
                            view! { <rect width="2.5" height="8" class="tile-mark"></rect> }.into_any()
                        }
                        Texture::Cross => {
                            view! {
                                <rect width="2" height="8" class="tile-mark"></rect>
                                <rect width="8" height="2" class="tile-mark"></rect>
                            }
                                .into_any()
                        }
                    };
                    view! {
                        <pattern
                            id=format!("vitals-tile-{id}")
                            width="8"
                            height="8"
                            patternUnits="userSpaceOnUse"
                            patternTransform=transform
                        >
                            <rect width="8" height="8" class=*class></rect>
                            {mark}
                        </pattern>
                    }
                })
                .collect_view()}
        </defs>
    }
}
