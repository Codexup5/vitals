//! The window frame: the brand and the navigation over the seven modules and the settings.

use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::components::{A, Outlet};
use leptos_router::hooks::use_navigate;

use vitals_ipc::{Section, command};

use crate::ipc;
use crate::modules::Module;
use crate::preferences::PreferencesStore;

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
    let is_shown = move |module: Module| {
        module != Module::Runners || has_runners.get().and_then(Result::ok) != Some(false)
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
                        {Module::ALL
                            .into_iter()
                            .map(|module| {
                                view! {
                                    <li hidden=move || !is_shown(module)>
                                        <A href=format!("/{}", module.id()) attr:class="nav-link">
                                            {move || module.title(store.locale())}
                                        </A>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                    <ul class="nav nav-settings">
                        <li>
                            <A href="/settings" attr:class="nav-link">
                                {move || texts().settings}
                            </A>
                        </li>
                    </ul>
                </nav>
            </aside>
            <div class="content">{children()}</div>
        </div>
    }
}
