//! The window frame: the brand and the navigation over the sections: the overview, the modules and the settings.

use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::components::{A, Outlet};
use leptos_router::hooks::use_navigate;

use vitals_ipc::{Section, command};

use super::icons::{Glyph, Icon};
use crate::i18n::Locale;
use crate::ipc;
use crate::modules::Module;
use crate::preferences::PreferencesStore;

/// The icon of a section in the sidebar
const fn icon_of(section: Section) -> Icon {
    match section {
        Section::Overview => Icon::Overview,
        Section::Errors => Icon::Errors,
        Section::Disks => Icon::Disks,
        Section::Runners => Icon::Runners,
        Section::Sensors => Icon::Sensors,
        Section::Startup => Icon::Startup,
        Section::Updates => Icon::Updates,
        Section::Network => Icon::Network,
        Section::Optimize => Icon::Optimize,
        Section::Settings => Icon::Settings,
    }
}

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
    // The brief: the runners module is hidden on a PC with neither Docker nor a runner; shown until the core answers
    let has_runners =
        LocalResource::new(|| async { ipc::call::<bool, _>(command::RUNNERS_PRESENT, &()).await });
    // The tray asks for a section by its id; an id the window does not know is ignored
    let navigate = use_navigate();
    ipc::on_navigate(move |id| {
        if let Some(section) = Section::parse(&id) {
            navigate(section.path(), NavigateOptions::default());
        }
    });
    let is_shown = move |section: Section| {
        section != Section::Runners || has_runners.get().and_then(Result::ok) != Some(false)
    };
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
            <aside class="sidebar">
                <p class="brand">
                    <span class="brand-mark" aria-hidden="true"></span>
                    {move || texts().brand}
                </p>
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
    }
}
