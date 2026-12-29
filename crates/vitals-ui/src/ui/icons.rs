//! Line icons: one 24x24 outline per section, window control and state.
//!
//! The shapes are taken from Lucide <https://lucide.dev>, ISC License:
//! Copyright (c) for portions of Lucide are held by Cole Bemis 2013-2022 as part of Feather (MIT).
//! All other copyright (c) for Lucide are held by Lucide Contributors 2022.
//! Permission to use, copy, modify, and/or distribute this software for any purpose with or without fee is hereby
//! granted, provided that the above copyright notice and this permission notice appear in all copies. The software is
//! provided "as is", without warranty of any kind.
//!
//! An icon is drawn with the current text colour and is hidden from assistive technology: the word beside it, or the
//! label of its button, carries the meaning.

use leptos::prelude::*;
use vitals_ipc::Section;

/// The icons of the window
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Overview,
    Errors,
    Disks,
    Runners,
    Sensors,
    Startup,
    Updates,
    Network,
    Optimize,
    Settings,
    Minimize,
    Maximize,
    Restore,
    Close,
    Alert,
    Check,
    Empty,
    Chip,
    Card,
    Memory,
    Chevron,
}

/// The strokes of the parts of the PC, kept apart so that `Icon::paths` stays readable
const CHIP: &[&str] = &[
    "M6 6h12v12h-12z",
    "M10 10h4v4h-4z",
    "M9 2v4",
    "M15 2v4",
    "M9 18v4",
    "M15 18v4",
    "M2 9h4",
    "M2 15h4",
    "M18 9h4",
    "M18 15h4",
];
const CARD: &[&str] = &[
    "M2 6h20v11h-20z",
    "M6 17v3",
    "M10 17v3",
    "M15.5 9a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z",
    "M6 10h4",
];
const MEMORY: &[&str] = &[
    "M2 7h20v9h-20z",
    "M6 16v3",
    "M10 16v3",
    "M14 16v3",
    "M18 16v3",
    "M7 10v3",
    "M12 10v3",
    "M17 10v3",
];

impl Icon {
    /// Every icon, in the order of the enum
    pub const ALL: [Self; 21] = [
        Self::Overview,
        Self::Errors,
        Self::Disks,
        Self::Runners,
        Self::Sensors,
        Self::Startup,
        Self::Updates,
        Self::Network,
        Self::Optimize,
        Self::Settings,
        Self::Minimize,
        Self::Maximize,
        Self::Restore,
        Self::Close,
        Self::Alert,
        Self::Check,
        Self::Empty,
        Self::Chip,
        Self::Card,
        Self::Memory,
        Self::Chevron,
    ];

    /// The `d` attributes of the strokes that draw the icon
    pub const fn paths(self) -> &'static [&'static str] {
        match self {
            Self::Overview => &[
                "M4 3h5a1 1 0 0 1 1 1v7a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1z",
                "M15 3h5a1 1 0 0 1 1 1v3a1 1 0 0 1-1 1h-5a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1z",
                "M15 12h5a1 1 0 0 1 1 1v7a1 1 0 0 1-1 1h-5a1 1 0 0 1-1-1v-7a1 1 0 0 1 1-1z",
                "M4 16h5a1 1 0 0 1 1 1v3a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1v-3a1 1 0 0 1 1-1z",
            ],
            Self::Errors => &[
                "m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3",
                "M12 9v4",
                "M12 17h.01",
            ],
            Self::Disks => &[
                "M22 12H2",
                "M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z",
                "M6 16h.01",
                "M10 16h.01",
            ],
            Self::Runners => &[
                "M4 2h16a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2z",
                "M4 14h16a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-4a2 2 0 0 1 2-2z",
                "M6 6h.01",
                "M6 18h.01",
            ],
            Self::Sensors => &["M14 4v10.54a4 4 0 1 1-4 0V4a2 2 0 0 1 4 0z"],
            Self::Startup => &["M12 2v10", "M18.4 6.6a9 9 0 1 1-12.77.04"],
            Self::Updates => &[
                "M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8",
                "M21 3v5h-5",
                "M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16",
                "M8 16H3v5",
            ],
            Self::Network => &[
                "M12 20h.01",
                "M2 8.82a15 15 0 0 1 20 0",
                "M5 12.859a10 10 0 0 1 14 0",
                "M8.5 16.429a5 5 0 0 1 7 0",
            ],
            Self::Optimize => &[
                "M4 14a1 1 0 0 1-.78-1.63l9.9-10.2a.5.5 0 0 1 .86.46l-1.92 6.02A1 1 0 0 0 13 10h7a1 1 0 0 1 .78 1.63l-9.9 10.2a.5.5 0 0 1-.86-.46l1.92-6.02A1 1 0 0 0 11 14z",
            ],
            Self::Settings => &[
                "M10 5H3",
                "M12 19H3",
                "M14 3v4",
                "M16 17v4",
                "M21 12h-9",
                "M21 19h-5",
                "M21 5h-7",
                "M8 10v4",
                "M8 12H3",
            ],
            Self::Minimize => &["M5 12h14"],
            Self::Maximize => {
                &["M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"]
            }
            Self::Restore => &[
                "M10 8h10a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H10a2 2 0 0 1-2-2V10a2 2 0 0 1 2-2z",
                "M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2",
            ],
            Self::Close => &["M18 6 6 18", "m6 6 12 12"],
            Self::Alert => &[
                "M2 12a10 10 0 1 0 20 0 10 10 0 1 0-20 0",
                "M12 8v4",
                "M12 16h.01",
            ],
            Self::Check => &["M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20z", "m9 12 2 2 4-4"],
            Self::Empty => &[
                "M22 12h-6l-2 3h-4l-2-3H2",
                "M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z",
            ],
            Self::Chip => CHIP,
            Self::Card => CARD,
            Self::Memory => MEMORY,
            Self::Chevron => &["m6 9 6 6 6-6"],
        }
    }
}

/// The icon of a section: the sidebar and the tile of its module draw the same one
pub const fn icon_of(section: Section) -> Icon {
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

/// An icon drawn as an inline SVG in the colour of the text around it
#[component]
pub fn Glyph(icon: Icon) -> impl IntoView {
    view! {
        <svg
            class="glyph"
            viewBox="0 0 24 24"
            width="24"
            height="24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.7"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
        >
            {icon.paths().iter().map(|d| view! { <path d=*d /> }).collect_view()}
        </svg>
    }
}

#[cfg(test)]
mod tests {
    use super::Icon;

    #[test]
    fn every_icon_has_strokes() {
        for icon in Icon::ALL {
            assert!(!icon.paths().is_empty(), "{icon:?} draws nothing");
            assert!(
                icon.paths().iter().all(|d| d.starts_with(['M', 'm'])),
                "{icon:?} has a stroke that does not start with a move"
            );
        }
    }
}
