//! The language and the theme of the window. The palette is Windows 11: dark, or light on `data-theme='light'`. The
//! theme has three states: `System` (the default) follows the colour scheme of Windows and changes with it, `Dark` and
//! `Light` stay as picked. They survive a restart in the `WebView` storage; when the storage is blocked they last for
//! the session only.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::i18n::Locale;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    #[default]
    System,
    Dark,
    Light,
}

impl Theme {
    pub const ALL: [Self; 3] = [Self::System, Self::Dark, Self::Light];

    /// The stored value
    pub const fn code(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    /// The value of `data-theme`: `System` takes the colour scheme of Windows
    pub const fn resolve(self, prefers_dark: bool) -> &'static str {
        match self {
            Self::System if prefers_dark => "dark",
            Self::System | Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Preferences {
    pub locale: Locale,
    pub theme: Theme,
}

/// What the storage holds; a field that does not read falls back on its own
#[derive(Debug, Deserialize)]
struct Stored {
    #[serde(default)]
    locale: Option<String>,
    #[serde(default)]
    theme: Option<serde_json::Value>,
}

/// The stored preferences, field by field; the language of Windows and the theme of Windows fill what is missing.
pub fn parse(stored: Option<&str>, language: &str) -> Preferences {
    let fallback = Preferences {
        locale: Locale::detect(language),
        theme: Theme::System,
    };
    let Some(stored) = stored.and_then(|text| serde_json::from_str::<Stored>(text).ok()) else {
        return fallback;
    };
    Preferences {
        locale: stored
            .locale
            .as_deref()
            .and_then(Locale::parse)
            .unwrap_or(fallback.locale),
        theme: stored
            .theme
            .and_then(|theme| serde_json::from_value(theme).ok())
            .unwrap_or(fallback.theme),
    }
}

fn serialize(preferences: Preferences) -> String {
    let stored = serde_json::json!({ "locale": preferences.locale.code(), "theme": preferences.theme.code() });
    stored.to_string()
}

#[cfg(target_arch = "wasm32")]
mod window {
    use wasm_bindgen::{JsCast, prelude::Closure};

    use super::{Preferences, parse, serialize};

    const STORAGE_KEY: &str = "vitals.preferences";

    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok().flatten()
    }

    pub fn load() -> Preferences {
        let language = web_sys::window()
            .and_then(|window| window.navigator().language())
            .unwrap_or_default();
        let stored = storage().and_then(|storage| storage.get_item(STORAGE_KEY).ok().flatten());
        parse(stored.as_deref(), &language)
    }

    pub fn save(preferences: Preferences) {
        if let Some(storage) = storage() {
            // A blocked storage keeps the choice for this session only
            let _ = storage.set_item(STORAGE_KEY, &serialize(preferences));
        }
    }

    fn dark_scheme() -> Option<web_sys::MediaQueryList> {
        web_sys::window()?
            .match_media("(prefers-color-scheme: dark)")
            .ok()
            .flatten()
    }

    /// Calls back when Windows changes its colour scheme; set once, for the life of the window
    pub fn watch(on_change: impl Fn() + 'static) {
        let Some(scheme) = dark_scheme() else {
            return;
        };
        let callback = Closure::<dyn Fn()>::new(on_change);
        scheme.set_onchange(Some(callback.as_ref().unchecked_ref()));
        callback.forget();
    }

    pub fn apply(preferences: Preferences) {
        let Some(root) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.document_element())
        else {
            return;
        };
        let _ = root.set_attribute("lang", preferences.locale.code());
        let prefers_dark = dark_scheme().is_some_and(|scheme| scheme.matches());
        let _ = root.set_attribute("data-theme", preferences.theme.resolve(prefers_dark));
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod window {
    use super::{Preferences, parse};

    pub fn load() -> Preferences {
        parse(None, "en")
    }

    pub fn save(preferences: Preferences) {
        let _ = super::serialize(preferences);
    }

    pub const fn apply(_: Preferences) {}

    pub fn watch(_: impl Fn() + 'static) {}
}

/// The preferences of the window, shared through the Leptos context.
#[derive(Debug, Clone, Copy)]
pub struct PreferencesStore(RwSignal<Preferences>);

impl PreferencesStore {
    pub fn provide() -> Self {
        let preferences = window::load();
        window::apply(preferences);
        let signal = RwSignal::new(preferences);
        // The colour scheme of Windows matters only while the theme follows it
        window::watch(move || {
            let current = signal.get_untracked();
            if current.theme == Theme::System {
                window::apply(current);
            }
        });
        let store = Self(signal);
        provide_context(store);
        store
    }

    pub fn get() -> Self {
        use_context::<Self>().unwrap_or_else(Self::provide)
    }

    pub fn locale(self) -> Locale {
        self.0.get().locale
    }

    pub fn theme(self) -> Theme {
        self.0.get().theme
    }

    pub fn update(self, change: impl FnOnce(&mut Preferences)) {
        self.0.update(change);
        let preferences = self.0.get_untracked();
        window::save(preferences);
        window::apply(preferences);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stored(locale: Locale, theme: Theme) -> Preferences {
        Preferences { locale, theme }
    }

    #[test]
    fn takes_the_windows_language_and_the_system_theme_when_nothing_is_stored() {
        assert_eq!(parse(None, "ru-RU"), stored(Locale::Ru, Theme::System));
    }

    #[test]
    fn keeps_stored_values() {
        assert_eq!(
            parse(Some(r#"{"locale":"en","theme":"light"}"#), "ru-RU"),
            stored(Locale::En, Theme::Light)
        );
        assert_eq!(parse(Some(r#"{"theme":"dark"}"#), "en").theme, Theme::Dark);
        assert_eq!(
            parse(Some(r#"{"theme":"system"}"#), "en").theme,
            Theme::System
        );
    }

    #[test]
    fn reads_back_what_it_wrote() {
        for theme in Theme::ALL {
            let written = serialize(stored(Locale::En, theme));
            assert_eq!(parse(Some(&written), "ru-RU"), stored(Locale::En, theme));
        }
    }

    #[test]
    fn replaces_an_unknown_value_field_by_field() {
        let parsed = parse(Some(r#"{"locale":"de","theme":"light"}"#), "ru-RU");
        assert_eq!(parsed.locale, Locale::Ru);
        assert_eq!(parsed.theme, Theme::Light);
        assert_eq!(parse(Some("not json"), "en-US").locale, Locale::En);
        assert_eq!(parse(Some(r#"{"theme":42}"#), "en").theme, Theme::System);
        assert_eq!(
            parse(Some(r#"{"theme":"sepia"}"#), "en").theme,
            Theme::System
        );
    }

    #[test]
    fn resolves_the_theme_against_the_colour_scheme_of_windows() {
        assert_eq!(Theme::System.resolve(true), "dark");
        assert_eq!(Theme::System.resolve(false), "light");
        assert_eq!(Theme::Dark.resolve(false), "dark");
        assert_eq!(Theme::Light.resolve(true), "light");
    }
}
