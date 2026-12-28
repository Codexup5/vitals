//! The window frame: the title bar and the navigation over the sections: the overview, the modules and the settings.

use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::components::{A, Outlet};
use leptos_router::hooks::use_navigate;

use vitals_ipc::Section;

use super::icons::{Glyph, icon_of};
use super::titlebar::Titlebar;
use crate::i18n::Locale;
use crate::ipc;
use crate::modules::Module;
use crate::overview_store::OverviewStore;
use crate::preferences::PreferencesStore;
use crate::views::shell::{nav_value, needs_attention, pc_card};

/// The label of a section in the sidebar
fn label_of(section: Section, locale: Locale) -> &'static str {
    match section {
        Section::Overview => locale.texts().app.overview,
        Section::Settings => locale.texts().app.settings,
        _ => Module::parse(section.id()).map_or("", |module| module.title(locale)),
    }
}

#[component]
pub fn LayoutOutlet() -> impl IntoView {
    view! {
        <Layout>
            <Outlet />
        </Layout>
    }
}

/// What stands beside the label of a module: its value, drawn as a badge when the core lists the module for
/// attention, and a dot when such a module has no value
#[component]
fn NavMark(module: Module) -> impl IntoView {
    let store = PreferencesStore::get();
    let overview = OverviewStore::get();
    let mark = Memo::new(move |_| {
        let locale = store.locale();
        overview.with(|state| {
            state.answer.as_ref().map_or((None, false), |answer| {
                (
                    nav_value(answer, module, locale),
                    needs_attention(answer, module),
                )
            })
        })
    });
    move || match mark.get() {
        (value, true) => {
            let is_dot = value.is_none();
            view! {
                <span class="nav-badge" class:nav-dot=is_dot>
                    {value}
                    <span class="visually-hidden">
                        {move || store.locale().texts().menu.needs_attention}
                    </span>
                </span>
            }
            .into_any()
        }
        (Some(value), false) => view! { <span class="nav-value">{value}</span> }.into_any(),
        (None, false) => ().into_any(),
    }
}

/// The uptime of the PC, the time of the last check and the button that reads the overview again; absent until the
/// first answer. The button stays in place across answers, so it keeps the focus
#[component]
fn PcInfo() -> impl IntoView {
    let store = PreferencesStore::get();
    let overview = OverviewStore::get();
    let card = Memo::new(move |_| {
        let locale = store.locale();
        overview.with(|state| state.answer.as_ref().map(|answer| pc_card(answer, locale)))
    });
    let is_reading = move || overview.with(|state| state.is_reading);

    view! {
        <Show when=move || card.with(Option::is_some)>
            <div class="pc-card">
                <p>{move || card.get().map(|card| card.uptime)}</p>
                <p>{move || card.get().map(|card| card.checked)}</p>
                <button type="button" disabled=is_reading on:click=move |_| overview.ask()>
                    {move || store.locale().texts().menu.check_again}
                </button>
            </div>
        </Show>
    }
}

#[component]
pub fn Layout(children: Children) -> impl IntoView {
    let store = PreferencesStore::get();
    let texts = move || &store.locale().texts().app;
    // The frame asks once at start, for the streak of the title bar and the sections of the menu
    let overview = OverviewStore::get();
    overview.ask();
    // The brief: the runners module is hidden on a PC with neither Docker nor a runner, and until the core answers;
    // a failed first answer hides nothing
    let has_runners = Memo::new(move |_| {
        overview.with(|state| {
            state
                .answer
                .as_ref()
                .map_or_else(|| state.error.is_some(), |answer| answer.runners.is_some())
        })
    });
    // The tray asks for a section by its id; an id the window does not know is ignored
    let navigate = use_navigate();
    ipc::on_navigate(move |id| {
        if let Some(section) = Section::parse(&id) {
            navigate(section.path(), NavigateOptions::default());
        }
    });
    let is_shown = move |section: Section| section != Section::Runners || has_runners.get();
    let item = move |section: Section| {
        let module = Module::parse(section.id());
        view! {
            <li hidden=move || !is_shown(section)>
                <A
                    href=section.path()
                    exact=section == Section::Overview
                    attr:class="nav-link"
                >
                    <Glyph icon=icon_of(section) />
                    <span class="nav-label">{move || label_of(section, store.locale())}</span>
                    {module.map(|module| view! { <NavMark module /> })}
                </A>
            </li>
        }
    };

    view! {
        <div class="layout">
            <Titlebar />
            <div class="layout-body">
                <aside class="sidebar">
                    <nav aria-label=move || texts().modules>
                        <ul class="nav">
                            {Section::ALL
                                .into_iter()
                                .filter(|section| *section != Section::Settings)
                                .map(item)
                                .collect_view()}
                        </ul>
                        <div class="nav-foot">
                            <PcInfo />
                            <ul class="nav nav-settings">{item(Section::Settings)}</ul>
                        </div>
                    </nav>
                </aside>
                <div class="content">{children()}</div>
            </div>
        </div>
    }
}
