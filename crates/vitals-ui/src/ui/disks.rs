//! The disks screen: the verdict with what can be freed, then two columns (the cleanup lists and the folder map), then
//! the volumes and the drives. The calls to the core are here; the blocks of `disks/` only draw. The scan runs in the
//! core; while it runs the screen asks how far it got once a second.

mod cleanup;
mod hardware;
mod lists;
mod map;
mod verdict;

use std::time::Duration;

use cleanup::CleanupDialog;
use hardware::Hardware;
use leptos::prelude::*;
use leptos::task::spawn_local;
use lists::{Lists, RowWiring};
use map::FolderMap;
use verdict::VerdictBlock;
use vitals_ipc::{
    Candidate, CleanupPreview, CleanupPreviewArgs, CleanupReport, CleanupRunArgs, DisksOverview,
    RevealPathArgs, ScanResult, ScanStatus, command,
};

use super::widgets::{Failure, Skeleton, SkeletonKind};
use crate::i18n::Locale;
use crate::ipc::{self, IpcError};
use crate::preferences::PreferencesStore;
use crate::views::disks::cleanup::{CleanupStage, Question, outcome_of, question_of};
use crate::views::disks::lists::{CleanupLists, cleanup_lists};
use crate::views::disks::ticks::Ticks;
use crate::views::disks::verdict::{Deed, DisksVerdict, VerdictInput, verdict_of};
use crate::views::disks::{Shown, scan_label};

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

/// Opens Explorer on a path of the last scan; a failure is shown by the block that asked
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
    let map_reveal_failed = RwSignal::new(false);
    // Kept here, not in the map: a refresh draws its tiles anew
    let group = RwSignal::new(None);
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
    let on_map_reveal = Callback::new(move |path: String| reveal_path(path, map_reveal_failed));
    let on_reread = Callback::new(move |()| overview.refetch());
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
                <Show
                    when=move || finished_at.get().is_some()
                    fallback=move || view! { <Unscanned locale /> }
                >
                    <div class="disks-columns">
                        <Lists lists wiring reveal_failed locale />
                        <FolderMap
                            shown
                            picked=group
                            reveal_failed=map_reveal_failed
                            on_reveal=on_map_reveal
                            locale
                        />
                    </div>
                </Show>
                <Hardware shown on_retry=on_reread locale />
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
                        <div class="disks-wait">
                            {(0..5)
                                .map(|_| view! { <Skeleton kind=SkeletonKind::Block /> })
                                .collect_view()}
                        </div>
                    }
                })
        }}
    }
}

/// Where the lists and the map will stand, before the first scan
#[component]
fn Unscanned(locale: Signal<Locale>) -> impl IntoView {
    view! {
        <section class="card disks-soon">
            <p class="muted">{move || locale.get().texts().disks.unscanned_hint}</p>
        </section>
    }
}
