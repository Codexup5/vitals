//! The Optimization section: focus chips, the settings of the chosen focuses with a check each, the preview of a run
//! with its UAC line, the outcome with "Restart Explorer" when it is needed, and the journal with "Revert".

use leptos::prelude::*;
use leptos::task::spawn_local;
use vitals_ipc::{
    ApplyOutcome, Focus, JournalRun, OptimizeOverview, OptimizePlan, PreviewArgs, RevertArgs,
    TweakId, command,
};

use super::icons::Icon;
use super::widgets::{ConfirmDialog, Empty, Eyebrow, Failure, Skeleton, SkeletonKind, Tag};
use crate::i18n::Locale;
use crate::ipc::{self, IpcError};
use crate::preferences::PreferencesStore;
use crate::views::disks::Tone;
use crate::views::optimize::{
    FocusGroup, HiddenLine, JournalLine, OptimizeReady, OptimizeView, OutcomeView, PreviewView,
    StepMark, ValueLine, WizardStage, WizardView, default_checks, focus_chips, journal_view,
    maximum_checks, next_stage, optimize_view, outcome_view, preview_view, previous_stage,
    wizard_view,
};

type Answer<T> = LocalResource<Result<T, IpcError>>;

/// What the last call of a button came to, when it needs saying
#[derive(Debug, Clone, PartialEq)]
enum Step {
    Idle,
    Busy,
    /// What to say: the kind of the failure
    Failed(&'static str),
}

/// Next on the check asks the plan; its answer moves the wizard on
fn ask_plan(
    to_apply: usize,
    checked: RwSignal<Vec<TweakId>>,
    stage: RwSignal<WizardStage>,
    preview: RwSignal<Option<OptimizePlan>>,
    outcome: RwSignal<Option<ApplyOutcome>>,
    step: RwSignal<Step>,
    locale: Signal<Locale>,
) {
    step.set(Step::Busy);
    outcome.set(None);
    let args = PreviewArgs {
        checked: checked.get_untracked(),
        enable_protection: false,
    };
    spawn_local(async move {
        let answer: Result<OptimizePlan, IpcError> =
            ipc::call(command::OPTIMIZE_PREVIEW, &args).await;
        let next = match &answer {
            Ok(_) => Step::Idle,
            Err(error) => Step::Failed(error.text(locale.get_untracked())),
        };
        if step.try_set(next).is_none()
            && let Ok(plan) = answer
        {
            // The checks or the stage moved on while the machine was read: the plan is for the old ones, drop it
            let is_current = checked.try_with_untracked(|now| *now == args.checked) == Some(true)
                && stage.try_get_untracked() == Some(WizardStage::Check);
            if is_current {
                preview.set(Some(plan));
                stage.set(next_stage(WizardStage::Check, to_apply, true));
            }
        }
    });
}

#[component]
pub fn OptimizePage() -> impl IntoView {
    let store = PreferencesStore::get();
    let locale = Signal::derive(move || store.locale());
    let overview: Answer<OptimizeOverview> = LocalResource::new(|| async {
        ipc::call::<OptimizeOverview, _>(command::OPTIMIZE_OVERVIEW, &()).await
    });
    let journal: Answer<Vec<JournalRun>> = LocalResource::new(|| async {
        ipc::call::<Vec<JournalRun>, _>(command::OPTIMIZE_JOURNAL, &()).await
    });
    let focuses = RwSignal::new(Vec::<Focus>::new());
    let checked = RwSignal::new(Vec::<TweakId>::new());
    // A reload starts at the profile: the plan must be read from the machine again
    let stage = RwSignal::new(WizardStage::Profile);
    let preview = RwSignal::new(None::<OptimizePlan>);
    let outcome = RwSignal::new(None::<ApplyOutcome>);
    let step = RwSignal::new(Step::Idle);
    // The run a revert works on: an apply waits for it, and a revert waits for an apply
    let reverting = RwSignal::new(None::<i64>);

    // The checks follow the defaults whenever the machine is read again or the focuses change
    Effect::new(move |_| {
        let chosen = focuses.get();
        if let Some(Ok(read)) = overview.get().as_ref() {
            checked.set(default_checks(read, &chosen));
        }
        preview.set(None);
    });

    let view_model = move || {
        optimize_view(
            overview
                .get()
                .as_ref()
                .map(|answer| answer.as_ref().map_err(|error| error.text(locale.get()))),
            &focuses.get(),
            &checked.get(),
            locale.get(),
        )
    };
    let set_checks = move |pick: fn(&OptimizeOverview, &[Focus]) -> Vec<TweakId>| {
        if let Some(Ok(read)) = overview.get_untracked().as_ref() {
            checked.set(pick(read, &focuses.get_untracked()));
            preview.set(None);
        }
    };
    let ask_preview = move |to_apply: usize| {
        ask_plan(to_apply, checked, stage, preview, outcome, step, locale);
    };
    let start_over = move || {
        outcome.set(None);
        preview.set(None);
        step.set(Step::Idle);
        focuses.set(Vec::new());
        if let Some(Ok(read)) = overview.get_untracked().as_ref() {
            checked.set(default_checks(read, &[]));
        }
        stage.set(WizardStage::Profile);
    };

    view! {
        <main class="page">
            <Heading overview journal locale />
            <p class="muted">{move || locale.get().texts().optimize.hint}</p>
            {move || match view_model() {
                OptimizeView::Loading => view! { <Skeleton kind=SkeletonKind::Rows(4) /> }.into_any(),
                OptimizeView::Error(message) => {
                    view! { <Failure message retry=locale.get().texts().common.retry on_retry=move || overview.refetch() /> }
                        .into_any()
                }
                OptimizeView::Ready(ready) => {
                    view! {
                        <Wizard
                            ready
                            focuses
                            checked
                            stage
                            preview
                            outcome
                            step
                            reverting
                            overview
                            journal
                            set_checks
                            ask_preview
                            locale
                        />
                    }
                        .into_any()
                }
            }}
            {move || match step.get() {
                Step::Failed(text) => Some(view! { <p role="alert">{text}</p> }),
                Step::Idle | Step::Busy => None,
            }}
            {move || outcome.get().map(|done| view! { <Outcome view=outcome_view(&done, false, locale.get()) start_over locale /> })}
            <Journal journal overview step busy=reverting locale />
        </main>
    }
}

#[component]
fn Heading(
    overview: Answer<OptimizeOverview>,
    journal: Answer<Vec<JournalRun>>,
    locale: Signal<Locale>,
) -> impl IntoView {
    view! {
        <header class="page-header">
            <div class="page-heading">
                <Eyebrow>{move || locale.get().texts().optimize.eyebrow}</Eyebrow>
                <h1>{move || locale.get().texts().optimize.title}</h1>
                <div class="scan">
                    <button
                        type="button"
                        on:click=move |_| {
                            overview.refetch();
                            journal.refetch();
                        }
                    >
                        {move || locale.get().texts().optimize.refresh}
                    </button>
                </div>
            </div>
        </header>
    }
}

const fn mark_code(mark: StepMark) -> &'static str {
    match mark {
        StepMark::Done => "done",
        StepMark::Current => "current",
        StepMark::Ahead => "ahead",
    }
}

/// The three stages with their marks: the number or the check, the word, and `aria-current` on the stage at hand
#[component]
fn StageHeader(marks: Signal<[StepMark; 3]>, locale: Signal<Locale>) -> impl IntoView {
    let label = move |at: usize| {
        let texts = &locale.get().texts().optimize;
        [texts.stage_profile, texts.stage_check, texts.stage_apply][at]
    };
    view! {
        <ol class="stages">
            {(0..3)
                .map(|at| {
                    view! {
                        <li
                            class="stage"
                            data-mark=move || mark_code(marks.get()[at])
                            aria-current=move || (marks.get()[at] == StepMark::Current).then_some("step")
                        >
                            <span class="stage-number" aria-hidden="true">
                                {move || if marks.get()[at] == StepMark::Done { "✓".to_owned() } else { (at + 1).to_string() }}
                            </span>
                            <span>{move || label(at)}</span>
                        </li>
                    }
                })
                .collect_view()}
        </ol>
    }
}

/// The stage header and the panel of the stage at hand: the others stay hidden, so the choices survive a step back
#[component]
fn Wizard(
    ready: OptimizeReady,
    focuses: RwSignal<Vec<Focus>>,
    checked: RwSignal<Vec<TweakId>>,
    stage: RwSignal<WizardStage>,
    preview: RwSignal<Option<OptimizePlan>>,
    outcome: RwSignal<Option<ApplyOutcome>>,
    step: RwSignal<Step>,
    reverting: RwSignal<Option<i64>>,
    overview: Answer<OptimizeOverview>,
    journal: Answer<Vec<JournalRun>>,
    set_checks: impl Fn(fn(&OptimizeOverview, &[Focus]) -> Vec<TweakId>) + Copy + Send + Sync + 'static,
    ask_preview: impl Fn(usize) + Copy + Send + Sync + 'static,
    locale: Signal<Locale>,
) -> impl IntoView {
    let texts = &locale.get().texts().optimize;
    let to_apply = ready.to_apply;
    let wizard = Signal::derive(move || {
        preview.with(|plan| {
            wizard_view(
                stage.get(),
                to_apply,
                plan.as_ref(),
                step.get() == Step::Busy,
                reverting.get().is_some(),
            )
        })
    });
    // After a run the wizard is done: the outcome stands where the panels were
    let is_finished = move || outcome.get().is_some();
    let marks = Signal::derive(move || {
        if is_finished() {
            [StepMark::Done; 3]
        } else {
            wizard.get().marks
        }
    });
    let is_shown = move |at: WizardStage| !is_finished() && wizard.get().stage == at;
    let next = move || match wizard.get_untracked().stage {
        WizardStage::Check => ask_preview(to_apply),
        at => stage.set(next_stage(at, to_apply, false)),
    };
    let back = move || stage.set(previous_stage(wizard.get_untracked().stage));
    let is_busy = move || step.get() == Step::Busy;
    view! {
        <StageHeader marks locale />
        <section class="stage-panel" aria-labelledby="focuses-title" hidden=move || !is_shown(WizardStage::Profile)>
            <Focuses machine=ready.machine focuses locale />
            <div class="optimize-actions">
                <button type="button" disabled=move || !wizard.get().can_next on:click=move |_| next()>
                    {texts.next}
                </button>
            </div>
        </section>
        <section class="stage-panel" hidden=move || !is_shown(WizardStage::Check)>
            <div class="toggles">
                <span class="muted">{ready.summary}</span>
                <button type="button" on:click=move |_| set_checks(default_checks)>
                    {texts.defaults}
                </button>
                <button type="button" on:click=move |_| set_checks(maximum_checks)>
                    {texts.maximum}
                </button>
            </div>
            {if ready.groups.is_empty() {
                view! { <Empty text=texts.nothing_offered icon=Icon::Optimize /> }.into_any()
            } else {
                ready
                    .groups
                    .into_iter()
                    .map(|group| view! { <Group group checked preview locale /> })
                    .collect_view()
                    .into_any()
            }}
            <Hidden lines=ready.hidden locale />
            {(to_apply == 0).then(|| view! { <p class="muted">{texts.nothing_checked}</p> })}
            <div class="optimize-actions">
                <button type="button" on:click=move |_| back()>
                    {texts.back}
                </button>
                <button
                    type="button"
                    disabled=move || !wizard.get().can_next
                    aria-busy=move || is_busy().to_string()
                    on:click=move |_| next()
                >
                    {texts.next}
                </button>
            </div>
        </section>
        <section class="stage-panel" aria-labelledby="preview-title" hidden=move || !is_shown(WizardStage::Apply)>
            <h2 id="preview-title">{texts.preview_title}</h2>
            {move || {
                preview
                    .get()
                    .map(|plan| {
                        view! { <Plan view=preview_view(&plan, locale.get()) wizard checked preview outcome step overview journal locale /> }
                    })
            }}
            <div class="optimize-actions">
                <button type="button" on:click=move |_| back()>
                    {texts.back}
                </button>
            </div>
        </section>
    }
}

#[component]
fn Focuses(
    machine: String,
    focuses: RwSignal<Vec<Focus>>,
    locale: Signal<Locale>,
) -> impl IntoView {
    let texts = &locale.get().texts().optimize;
    let flip = move |focus: Focus| {
        focuses.update(|chosen| {
            if let Some(at) = chosen.iter().position(|one| *one == focus) {
                chosen.remove(at);
            } else {
                chosen.push(focus);
            }
        });
    };
    view! {
        <div class="section">
            <h2 id="focuses-title">{texts.focuses}</h2>
            <p class="muted">{machine}</p>
            <div class="toggles">
                {focus_chips(&focuses.get_untracked(), locale.get())
                    .into_iter()
                    .map(|chip| {
                        view! {
                            <button
                                type="button"
                                aria-pressed=chip.is_on.to_string()
                                on:click=move |_| flip(chip.focus)
                            >
                                {chip.label}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}

#[component]
fn Hidden(lines: Vec<HiddenLine>, locale: Signal<Locale>) -> impl IntoView {
    (!lines.is_empty()).then(|| {
        view! {
            <section class="section" aria-labelledby="hidden-title">
                <h2 id="hidden-title">{locale.get().texts().optimize.hidden_title}</h2>
                <ul class="optimize-hidden">
                    {lines
                        .into_iter()
                        .map(|line| {
                            view! {
                                <li>
                                    <span class="row-title">{line.title}</span>
                                    " · "
                                    <span class="muted">{line.reason}</span>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </section>
        }
    })
}

#[component]
fn Values(values: Vec<ValueLine>) -> impl IntoView {
    view! {
        <ul class="optimize-values">
            {values
                .into_iter()
                .map(|value| {
                    view! {
                        <li class="mono">
                            <span class="wrap">{value.name}</span>
                            ": "
                            <span>{value.was}</span>
                            " → "
                            <span>{value.becomes}</span>
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}

#[component]
fn Group(
    group: FocusGroup,
    checked: RwSignal<Vec<TweakId>>,
    preview: RwSignal<Option<OptimizePlan>>,
    locale: Signal<Locale>,
) -> impl IntoView {
    let toggle = move |id: TweakId| {
        checked.update(|ids| {
            if let Some(at) = ids.iter().position(|one| *one == id) {
                ids.remove(at);
            } else {
                ids.push(id);
            }
        });
        preview.set(None);
    };
    view! {
        <section class="section">
            <h2>{group.title}</h2>
            <div class="card">
                <ul class="rows">
                    {group
                        .lines
                        .into_iter()
                        .map(|line| {
                            let id = line.id;
                            view! {
                                <li class="row">
                                    <div class="row-main">
                                        <label class="row-check">
                                            <input
                                                type="checkbox"
                                                disabled=line.is_locked
                                                prop:checked=move || checked.with(|ids| ids.contains(&id))
                                                on:change=move |_| toggle(id)
                                            />
                                            <span class="row-title">{line.title}</span>
                                        </label>
                                        <Tag tone=line.state.1>{line.state.0}</Tag>
                                    </div>
                                    <span class="muted">{line.hint}</span>
                                    <div class="row-tags">
                                        <span class="muted">{line.effect}</span>
                                        {line.admin.map(|admin| view! { <Tag tone=Tone::Warn>{admin}</Tag> })}
                                    </div>
                                    <details class="optimize-details">
                                        <summary>{move || locale.get().texts().optimize.values}</summary>
                                        <Values values=line.values />
                                    </details>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </div>
        </section>
    }
}

#[component]
fn Plan(
    view: PreviewView,
    wizard: Signal<WizardView>,
    checked: RwSignal<Vec<TweakId>>,
    preview: RwSignal<Option<OptimizePlan>>,
    outcome: RwSignal<Option<ApplyOutcome>>,
    step: RwSignal<Step>,
    overview: Answer<OptimizeOverview>,
    journal: Answer<Vec<JournalRun>>,
    locale: Signal<Locale>,
) -> impl IntoView {
    let texts = &locale.get().texts().optimize;
    let protection = RwSignal::new(false);
    let is_confirming = RwSignal::new(false);
    let apply = move || {
        is_confirming.set(false);
        step.set(Step::Busy);
        let args = PreviewArgs {
            checked: checked.get_untracked(),
            enable_protection: protection.get_untracked(),
        };
        spawn_local(async move {
            let answer: Result<ApplyOutcome, IpcError> =
                ipc::call_within(command::OPTIMIZE_APPLY, &args, ipc::UAC_DEADLINE_MS).await;
            // An apply that did not answer may have written some values: the journal shows them
            let next = match &answer {
                Ok(_) => Step::Idle,
                Err(_) => Step::Failed(locale.get_untracked().texts().optimize.apply_failed),
            };
            // The page may be gone by the time the UAC prompt is answered
            if step.try_set(next).is_none() {
                outcome.set(answer.ok());
                preview.set(None);
                overview.refetch();
                journal.refetch();
            }
        });
    };
    view! {
        {view
            .groups
            .into_iter()
            .map(|group| {
                view! {
                    <h3>{group.title}</h3>
                    <div class="card">
                        <ul class="rows">
                            {group
                                .lines
                                .into_iter()
                                .map(|line| {
                                    view! {
                                        <li class="row">
                                            <div class="row-main">
                                                <span class="row-title">{line.title}</span>
                                                <span class="muted">{line.effect}</span>
                                            </div>
                                            <Values values=line.values />
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                    </div>
                }
            })
            .collect_view()}
        {view.already.map(|already| view! { <p class="muted">{already}</p> })}
        {view
            .needs_uac
            .then(|| {
                view! {
                    <label class="row-check">
                        <input
                            type="checkbox"
                            prop:checked=move || protection.get()
                            on:change=move |_| protection.update(|on| *on = !*on)
                        />
                        <span>{texts.protection}</span>
                    </label>
                }
            })}
        <div class="optimize-actions">
            <button
                type="button"
                disabled=move || !wizard.get().can_apply
                aria-busy=move || (step.get() == Step::Busy).to_string()
                on:click=move |_| is_confirming.set(true)
            >
                {move || if step.get() == Step::Busy { texts.applying.to_owned() } else { view.apply_label.clone() }}
            </button>
        </div>
        {move || {
            is_confirming
                .get()
                .then(|| {
                    view! {
                        <ConfirmDialog
                            open=is_confirming.into()
                            title=texts.apply_title
                            confirm=texts.apply_title
                            cancel=texts.cancel
                            on_confirm=apply
                            on_cancel=move || is_confirming.set(false)
                        >
                            <p>{view.rights_line}</p>
                        </ConfirmDialog>
                    }
                })
        }}
    }
}

#[component]
fn Outcome(
    view: OutcomeView,
    start_over: impl Fn() + Copy + Send + Sync + 'static,
    locale: Signal<Locale>,
) -> impl IntoView {
    let texts = &locale.get().texts().optimize;
    let explorer = RwSignal::new(None::<Result<(), ()>>);
    let is_restarting = RwSignal::new(false);
    let restart = move || {
        is_restarting.set(true);
        spawn_local(async move {
            let answer: Result<(), IpcError> = ipc::call(command::EXPLORER_RESTART, &()).await;
            if is_restarting.try_set(false).is_some() {
                return;
            }
            explorer.set(Some(answer.map_err(|_| ())));
        });
    };
    view! {
        <section class="section" aria-labelledby="outcome-title" role="status">
            <h2 id="outcome-title" class="visually-hidden">{texts.outcome_title}</h2>
            <p>
                <Tag tone=view.tone>{view.headline}</Tag>
            </p>
            {(!view.failures.is_empty())
                .then(|| {
                    view! {
                        <ul class="optimize-hidden">
                            {view
                                .failures
                                .into_iter()
                                .map(|title| {
                                    view! {
                                        <li>
                                            <span class="row-title">{title}</span>
                                            " · "
                                            <span class="muted">{texts.item_failed}</span>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                    }
                })}
            {view.restore.map(|restore| view! { <p class="muted">{restore}</p> })}
            {view.then.into_iter().map(|line| view! { <p>{line}</p> }).collect_view()}
            <div class="optimize-actions">
                {view
                    .offers_explorer
                    .then(|| {
                        view! {
                            <button
                                type="button"
                                disabled=move || is_restarting.get()
                                aria-busy=move || is_restarting.get().to_string()
                                on:click=move |_| restart()
                            >
                                {move || if is_restarting.get() { texts.restarting } else { texts.restart_explorer }}
                            </button>
                            {move || match explorer.get() {
                                Some(Ok(())) => Some(view! { <span class="muted">{texts.restarted}</span> }.into_any()),
                                Some(Err(())) => Some(view! { <span role="alert">{texts.failed}</span> }.into_any()),
                                None => None,
                            }}
                        }
                    })}
                <button type="button" on:click=move |_| start_over()>
                    {texts.start_over}
                </button>
            </div>
        </section>
    }
}

#[component]
fn Journal(
    journal: Answer<Vec<JournalRun>>,
    overview: Answer<OptimizeOverview>,
    step: RwSignal<Step>,
    busy: RwSignal<Option<i64>>,
    locale: Signal<Locale>,
) -> impl IntoView {
    let result = RwSignal::new(None::<OutcomeView>);
    // The run a revert waits to be confirmed for, with its label
    let pending = RwSignal::new(None::<(i64, String)>);
    let revert = move |run: i64| {
        busy.set(Some(run));
        result.set(None);
        spawn_local(async move {
            let answer: Result<ApplyOutcome, IpcError> = ipc::call_within(
                command::OPTIMIZE_REVERT,
                &RevertArgs { run },
                ipc::UAC_DEADLINE_MS,
            )
            .await;
            if busy.try_set(None).is_some() {
                return;
            }
            result.set(
                answer
                    .ok()
                    .map(|done| outcome_view(&done, true, locale.get_untracked())),
            );
            journal.refetch();
            overview.refetch();
        });
    };
    let lines = move || {
        journal.get().as_ref().map(|answer| {
            answer
                .as_ref()
                .map(|runs| journal_view(runs, locale.get()))
                .map_err(|error| error.text(locale.get()))
        })
    };
    let ask_revert = move || {
        pending.get().map(|(run, label)| {
            let texts = &locale.get().texts().optimize;
            let cancel = move || pending.set(None);
            let confirm = move || {
                pending.set(None);
                revert(run);
            };
            view! {
                <ConfirmDialog
                    open=Signal::derive(|| true)
                    title=texts.revert
                    confirm=texts.revert
                    cancel=texts.cancel
                    on_confirm=confirm
                    on_cancel=cancel
                >
                    <p>{label}</p>
                    <p>{texts.uac_line}</p>
                </ConfirmDialog>
            }
        })
    };
    view! {
        <section class="section" aria-labelledby="journal-title">
            <h2 id="journal-title">{move || locale.get().texts().optimize.journal_title}</h2>
            <p class="muted">{move || locale.get().texts().optimize.journal_hint}</p>
            {ask_revert}
            {move || result.get().map(|view| view! { <p role="status"><Tag tone=view.tone>{view.headline}</Tag></p> })}
            {move || match lines() {
                None => view! { <Skeleton kind=SkeletonKind::Rows(2) /> }.into_any(),
                Some(Err(message)) => {
                    view! { <Failure message retry=locale.get().texts().common.retry on_retry=move || journal.refetch() /> }
                        .into_any()
                }
                Some(Ok(lines)) if lines.is_empty() => {
                    view! { <p class="muted">{locale.get().texts().optimize.journal_empty}</p> }.into_any()
                }
                Some(Ok(lines)) => {
                    view! {
                        <div class="card">
                            <ul class="rows">
                                {lines.into_iter().map(|line| view! { <JournalItem line busy step pending locale /> }).collect_view()}
                            </ul>
                        </div>
                    }
                        .into_any()
                }
            }}
        </section>
    }
}

#[component]
fn JournalItem(
    line: JournalLine,
    busy: RwSignal<Option<i64>>,
    step: RwSignal<Step>,
    pending: RwSignal<Option<(i64, String)>>,
    locale: Signal<Locale>,
) -> impl IntoView {
    let texts = &locale.get().texts().optimize;
    let run = line.run;
    let label = line.label.clone();
    let is_busy = move || busy.get() == Some(run);
    view! {
        <li class="row">
            <div class="row-main">
                <span class="row-title">{line.label}</span>
                {line.is_reverted.then(|| view! { <Tag tone=Tone::Accent>{texts.reverted}</Tag> })}
            </div>
            <details class="optimize-details">
                <summary>{texts.values}</summary>
                <ul class="optimize-values">
                    {line
                        .changes
                        .into_iter()
                        .map(|(title, value)| {
                            view! {
                                <li>
                                    <span>{title}</span>
                                    <span class="mono wrap">{format!(" · {}: {} → {}", value.name, value.was, value.becomes)}</span>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </details>
            {(!line.is_reverted)
                .then(|| {
                    view! {
                        <button
                            type="button"
                            class="row-action"
                            disabled=move || busy.get().is_some() || step.get() == Step::Busy
                            aria-busy=move || is_busy().to_string()
                            on:click=move |_| pending.set(Some((run, label.clone())))
                        >
                            {move || if is_busy() { texts.reverting } else { texts.revert }}
                        </button>
                    }
                })}
        </li>
    }
}
