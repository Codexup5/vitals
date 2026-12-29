//! The disks screen: the verdict with what can be freed, then two columns (the cleanup lists and the folder map), then
//! the volumes and the drives. The calls to the core are here; the blocks of `disks/` only draw. The scan runs in the
//! core; while it runs the screen asks how far it got once a second.

mod cleanup;
mod hardware;
mod heading;
mod lists;
mod map;
mod verdict;

use std::time::Duration;

use cleanup::CleanupDialog;
use hardware::Hardware;
use heading::{Heading, Unread, Unscanned};
use leptos::prelude::*;
use leptos::task::spawn_local;
use lists::{Lists, RowWiring};
use map::FolderMap;
use verdict::VerdictBlock;
use vitals_ipc::{
    Candidate, CleanupPreview, CleanupPreviewArgs, CleanupReport, CleanupRunArgs, DisksOverview,
    RevealPathArgs, ScanResult, ScanStatus, command,
};

use crate::i18n::Locale;
use crate::ipc::{self, IpcError};
use crate::preferences::PreferencesStore;
use crate::views::disks::cleanup::{CleanupStage, Question, outcome_of, question_of};
use crate::views::disks::lists::cleanup_lists;
use crate::views::disks::scan::ScanWatch;
use crate::views::disks::ticks::Ticks;
use crate::views::disks::verdict::{Deed, DisksVerdict, VerdictInput, verdict_of};
use crate::views::disks::{PageState, Shown};

const SCAN_POLL: Duration = Duration::from_secs(1);

type Answer<T> = LocalResource<Result<T, IpcError>>;

/// Follows the scan: the status is polled once a second while it runs; when it ends, the overview is read again for the
/// new result, and the scan is over for the page once that has answered
fn watch_scan(overview: Answer<DisksOverview>) -> (RwSignal<ScanWatch>, Answer<ScanStatus>) {
    let status = LocalResource::new(|| async {
        ipc::call::<ScanStatus, _>(command::SCAN_STATUS, &()).await
    });
    let watch = RwSignal::new(ScanWatch::default());
    Effect::new(move |_| {
        let Some(answer) = status.get() else {
            return;
        };
        if watch.try_update(|watch| watch.told(answer.ok())) == Some(true) {
            overview.refetch();
        }
    });
    Effect::new(move |_| {
        if overview.get().is_some() {
            watch.update(ScanWatch::read);
        }
    });
    if let Ok(poll) = set_interval_with_handle(
        move || {
            if watch.with_untracked(|watch| watch.progress().is_some()) {
                status.refetch();
            }
        },
        SCAN_POLL,
    ) {
        on_cleanup(move || poll.clear());
    }
    (watch, status)
}

/// Asks the core to scan the home; the status is read again so the poll sees the scan run
fn start_scan(watch: RwSignal<ScanWatch>, failed: RwSignal<bool>, status: Answer<ScanStatus>) {
    watch.update(ScanWatch::ask);
    spawn_local(async move {
        let answer: Result<bool, IpcError> = ipc::call(command::SCAN_START, &()).await;
        // The page may be gone by the time the core answers: then there is nothing to update
        if failed.try_set(answer.is_err()).is_none() {
            watch.try_update(|watch| watch.asked(answer.is_ok()));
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
        // A failed run may have deleted a part, so its items are unticked too. The ticks outlive the page, so this holds
        // when the page is gone as well
        if let Some(finished_at) = finished_at {
            ticks.try_update(|ticks| ticks.untick(finished_at, &question.ids));
        }
        let Some(locale) = locale.try_get_untracked() else {
            return;
        };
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
    watch: RwSignal<ScanWatch>,
    ticks: RwSignal<Ticks>,
    stage: RwSignal<CleanupStage>,
    locale: Signal<Locale>,
) -> Memo<Option<DisksVerdict>> {
    Memo::new(move |_| {
        let scan = watch.get();
        let locale = locale.get();
        shown.with(|shown| {
            let overview = shown.overview.as_ref()?;
            Some(ticks.with(|ticks| {
                stage.with(|stage| {
                    let input = VerdictInput {
                        overview,
                        scan,
                        ticks,
                        stage,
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
    let (watch, status) = watch_scan(overview);
    let scan_busy = Signal::derive(move || watch.get().is_scanning());
    let scan_failed = RwSignal::new(false);
    let reveal_failed = RwSignal::new(false);
    let map_reveal_failed = RwSignal::new(false);
    // Kept here, not in the map: a refresh draws its tiles anew
    let group = RwSignal::new(None);
    // Provided above the router: what was ticked and unticked outlives a visit of the page
    let ticks = expect_context::<RwSignal<Ticks>>();
    let stage = RwSignal::new(CleanupStage::Idle);

    let page = Memo::new(move |_| shown.with(Shown::state));
    let finished_at =
        Memo::new(move |_| shown.with(|shown| scan_of(shown).map(|scan| scan.finished_at)));
    let lists = Memo::new(move |_| {
        let locale = locale.get();
        shown.with(|shown| scan_of(shown).map(|scan| cleanup_lists(&scan.candidates, locale)))
    });
    let ticked =
        Memo::new(move |_| shown.with(|shown| ticks.with(|ticks| ticks.ids(scan_of(shown)))));
    let verdict = watch_verdict(shown, watch, ticks, stage, locale);
    // A scan, a preview, the dialog or a cleanup is on: the ticks and the scan wait
    let locked = Signal::derive(move || scan_busy.get() || stage.with(CleanupStage::is_busy));

    // A new scan ends what was said of the last run, and so does a tick
    let scan = move || {
        stage.set(CleanupStage::Idle);
        start_scan(watch, scan_failed, status);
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
            <Unread shown page scan_failed on_retry=move || overview.refetch() locale />
            <Show when=move || matches!(page.get(), PageState::Unscanned | PageState::Ready)>
                <VerdictBlock verdict on_deed />
                <Show
                    when=move || page.get() == PageState::Ready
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
