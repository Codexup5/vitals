//! The markup of the window: Leptos components that draw what `views` computed.

mod appearance;
pub mod chart;
mod disks;
mod errors;
pub mod icons;
mod layout;
mod network;
mod optimize;
mod overview;
mod runners;
mod sensors;
mod settings;
mod startup;
mod titlebar;
mod updates;
pub mod widgets;

use leptos::prelude::*;
use leptos_router::components::{ParentRoute, Route, Router, Routes};
use leptos_router::hooks::use_params_map;
use leptos_router::path;

use crate::modules::Module;
use crate::overview_store::OverviewStore;
use crate::preferences::PreferencesStore;
use crate::views::disks::ticks::Ticks;
use widgets::Eyebrow;

#[component]
pub fn App() -> impl IntoView {
    PreferencesStore::provide();
    OverviewStore::provide();
    // Above the router, so leaving the Disks page does not forget what was ticked and unticked for the last scan
    provide_context(RwSignal::new(Ticks::default()));
    view! {
        <Router>
            <Routes fallback=|| view! { <layout::Layout><NotFound /></layout::Layout> }>
                <ParentRoute path=path!("") view=layout::LayoutOutlet>
                    <Route path=path!("") view=overview::OverviewPage />
                    <Route path=path!("errors") view=errors::ErrorsPage />
                    <Route path=path!("disks") view=disks::DisksPage />
                    <Route path=path!("updates") view=updates::UpdatesPage />
                    <Route path=path!("runners") view=runners::RunnersPage />
                    <Route path=path!("network") view=network::NetworkPage />
                    <Route path=path!("sensors") view=sensors::SensorsPage />
                    <Route path=path!("startup") view=startup::StartupPage />
                    <Route path=path!("optimize") view=optimize::OptimizePage />
                    <Route path=path!("settings") view=settings::SettingsPage />
                    <Route path=path!(":module") view=ModuleRoute />
                </ParentRoute>
            </Routes>
        </Router>
    }
}

/// A module that has no screen yet, or a section that does not exist.
#[component]
fn ModuleRoute() -> impl IntoView {
    let params = use_params_map();
    move || match params.with(|params| params.get("module").as_deref().and_then(Module::parse)) {
        Some(module) => view! { <ModulePage module /> }.into_any(),
        None => view! { <NotFound /> }.into_any(),
    }
}

#[component]
fn ModulePage(module: Module) -> impl IntoView {
    let store = PreferencesStore::get();
    move || {
        let locale = store.locale();
        let texts = &locale.texts().module_page;
        view! {
            <main class="page">
                <header class="page-heading">
                    <Eyebrow>{texts.eyebrow}</Eyebrow>
                    <h1>{module.title(locale)}</h1>
                </header>
                <p class="muted">{(texts.planned_stage)(module.stage())}</p>
            </main>
        }
    }
}

#[component]
fn NotFound() -> impl IntoView {
    let store = PreferencesStore::get();
    move || {
        let texts = &store.locale().texts().not_found;
        view! {
            <main class="page">
                <h1>{texts.title}</h1>
                <p>{texts.hint}</p>
                <a href="/">{texts.home}</a>
            </main>
        }
    }
}
