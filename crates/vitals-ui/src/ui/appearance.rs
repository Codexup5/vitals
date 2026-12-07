//! The language and the theme of the window: two groups of pressed-state buttons.

use leptos::prelude::*;

use crate::i18n::Locale;
use crate::preferences::{PreferencesStore, Theme};

#[component]
pub fn Appearance() -> impl IntoView {
    let store = PreferencesStore::get();
    let texts = move || &store.locale().texts().appearance;
    let theme_label = move |theme: Theme| match theme {
        Theme::System => texts().system,
        Theme::Dark => texts().dark,
        Theme::Light => texts().light,
    };
    view! {
        <section class="section" aria-labelledby="appearance-title">
            <h2 id="appearance-title">{move || texts().title}</h2>
            <div class="card settings-card">
                <div role="group" aria-labelledby="appearance-language">
                    <h3 id="appearance-language">{move || texts().language}</h3>
                    <div class="toggles">
                        {[Locale::Ru, Locale::En]
                            .into_iter()
                            .map(|locale| {
                                view! {
                                    <button
                                        type="button"
                                        lang=locale.code()
                                        aria-pressed=move || (store.locale() == locale).to_string()
                                        on:click=move |_| store.update(|preferences| preferences.locale = locale)
                                    >
                                        {move || match locale {
                                            Locale::Ru => texts().russian,
                                            Locale::En => texts().english,
                                        }}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>
                <div role="group" aria-labelledby="appearance-theme">
                    <h3 id="appearance-theme">{move || texts().theme}</h3>
                    <div class="toggles">
                        {Theme::ALL
                            .into_iter()
                            .map(|theme| {
                                view! {
                                    <button
                                        type="button"
                                        aria-pressed=move || (store.theme() == theme).to_string()
                                        on:click=move |_| store.update(|preferences| preferences.theme = theme)
                                    >
                                        {move || theme_label(theme)}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>
            </div>
        </section>
    }
}
