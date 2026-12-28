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

#[component]
pub fn Layout(children: Children) -> impl IntoView {
    let store = PreferencesStore::get();
    let texts = move || &store.locale().texts().app;
    // The frame asks once at start, for the streak of the title bar and the sections of the menu
    let overview = OverviewStore::get();
    overview.ask();
    // The brief: the runners module is hidden on a PC with neither Docker nor a runner, and until the core answers
    let has_runners = Memo::new(move |_| {
        overview.with(|state| {
            state
                .answer
                .as_ref()
                .is_some_and(|answer| answer.runners.is_some())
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
        view! {
            <li hidden=move || !is_shown(section)>
                <A
                    href=section.path()
                    exact=section == Section::Overview
                    attr:class="nav-link"
                >
                    <Glyph icon=icon_of(section) />
                    <span>{move || label_of(section, store.locale())}</span>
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
                        <ul class="nav nav-settings">{item(Section::Settings)}</ul>
                    </nav>
                </aside>
                <div class="content">{children()}</div>
            </div>
        </div>
    }
}
