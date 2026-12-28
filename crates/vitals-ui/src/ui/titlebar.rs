//! The own title bar: the brand, the crash streak and the window buttons. The bar drags the window; the buttons ask
//! the window through the bridge of `ipc`.

use leptos::ev;
use leptos::prelude::*;

use super::icons::{Glyph, Icon};
use super::widgets::Tag;
use crate::ipc::{self, WindowControl};
use crate::overview_store::OverviewStore;
use crate::preferences::PreferencesStore;
use crate::views::shell::title_status;

#[component]
pub fn Titlebar() -> impl IntoView {
    let store = PreferencesStore::get();
    let texts = move || &store.locale().texts().titlebar;
    // No answer yet, or a failed errors part, shows no pill
    let overview = OverviewStore::get();
    // The window is asked again whenever it is resized: maximizing and restoring both resize it
    let resized = RwSignal::new(0_u32);
    window_event_listener(ev::resize, move |_| resized.update(|count| *count += 1));
    let maximized = LocalResource::new(move || {
        resized.track();
        ipc::is_maximized()
    });
    let is_maximized = move || maximized.get().unwrap_or(false);
    let status = move || {
        let locale = store.locale();
        overview.with(|state| {
            let errors = state
                .answer
                .as_ref()
                .and_then(|answer| answer.errors.as_ref().ok());
            title_status(errors, locale)
        })
    };

    view! {
        <header class="titlebar" data-tauri-drag-region>
            <p class="brand" data-tauri-drag-region>
                <span class="brand-mark" aria-hidden="true" data-tauri-drag-region></span>
                <span data-tauri-drag-region>{move || store.locale().texts().app.brand}</span>
            </p>
            {move || {
                status()
                    .map(|(text, tone)| {
                        view! {
                            <span class="titlebar-status" data-tauri-drag-region>
                                <Tag tone=tone>{text}</Tag>
                            </span>
                        }
                    })
            }}
            <div class="caption-buttons">
                <button
                    type="button"
                    class="caption-button"
                    aria-label=move || texts().minimize
                    on:click=move |_| ipc::control_window(WindowControl::Minimize)
                >
                    <Glyph icon=Icon::Minimize />
                </button>
                <button
                    type="button"
                    class="caption-button"
                    aria-label=move || {
                        if is_maximized() { texts().restore } else { texts().maximize }
                    }
                    on:click=move |_| ipc::control_window(WindowControl::ToggleMaximize)
                >
                    {move || {
                        let icon = if is_maximized() { Icon::Restore } else { Icon::Maximize };
                        view! { <Glyph icon /> }
                    }}
                </button>
                <button
                    type="button"
                    class="caption-button caption-close"
                    aria-label=move || texts().close
                    on:click=move |_| ipc::control_window(WindowControl::Close)
                >
                    <Glyph icon=Icon::Close />
                </button>
            </div>
        </header>
    }
}
