//! The overview screen: the first screen of the window. Its heading only for now; the cards come with part 2.

use leptos::prelude::*;

use crate::preferences::PreferencesStore;

#[component]
pub fn OverviewPage() -> impl IntoView {
    let store = PreferencesStore::get();
    view! {
        <main class="page">
            <header class="page-heading">
                <h1>{move || store.locale().texts().overview.title}</h1>
            </header>
        </main>
    }
}
