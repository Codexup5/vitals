//! The question before a cleanup: the deletion cannot be undone, so the dialog lists what goes, as the core answered
//! for the ticked items.

use leptos::prelude::*;

use super::super::widgets::{ConfirmDialog, ConfirmTone};
use crate::i18n::Locale;
use crate::views::disks::cleanup::{CleanupStage, Question};

/// Open while the stage is the question. `on_run` gets the question only from its "Delete", and only when something
/// would go; "Cancel" and Esc delete nothing and keep the ticks.
#[component]
pub fn CleanupDialog(
    stage: RwSignal<CleanupStage>,
    on_run: Callback<Question>,
    locale: Signal<Locale>,
) -> impl IntoView {
    let texts = &locale.get_untracked().texts().disks;
    let is_asking =
        Signal::derive(move || stage.with(|stage| matches!(stage, CleanupStage::Asking(_))));
    let cancel = move || {
        if stage.with_untracked(|stage| matches!(stage, CleanupStage::Asking(_))) {
            stage.set(CleanupStage::Idle);
        }
    };
    let confirm = move || match stage.get_untracked() {
        CleanupStage::Asking(question) if !question.is_empty => on_run.run(question),
        // An empty plan has nothing to delete: confirming it only closes the question
        _ => cancel(),
    };
    view! {
        <ConfirmDialog
            open=is_asking
            title=texts.preview_title
            confirm=texts.confirm
            cancel=texts.cancel
            tone=ConfirmTone::Danger
            on_confirm=confirm
            on_cancel=cancel
        >
            {move || match stage.get() {
                CleanupStage::Asking(question) => {
                    view! { <Asked question locale=locale.get() /> }.into_any()
                }
                _ => ().into_any(),
            }}
        </ConfirmDialog>
    }
}

/// The rows with their total, then what the panel asks for or will not do
#[component]
fn Asked(question: Question, locale: Locale) -> impl IntoView {
    let texts = &locale.texts().disks;
    view! {
        {if question.is_empty {
            view! { <p>{texts.nothing_to_delete}</p> }.into_any()
        } else {
            view! {
                <ul class="disks-asked">
                    {question
                        .rows
                        .into_iter()
                        .map(|row| {
                            view! {
                                <li>
                                    <span>
                                        {row.title}
                                        {row
                                            .path
                                            .map(|path| view! { <small class="muted wrap">{path}</small> })}
                                    </span>
                                    <span class="nowrap">{row.size}</span>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
                <p class="disks-total">
                    <span>{texts.total_label}</span>
                    <span class="nowrap">{question.total}</span>
                </p>
                <p>{texts.no_bin}</p>
            }
                .into_any()
        }}
        {question.notes.into_iter().map(|note| view! { <p class="muted">{note}</p> }).collect_view()}
    }
}
