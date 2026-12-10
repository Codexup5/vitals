//! The frame of the window: its screens, the core events and the error every command answers with.

use serde::{Deserialize, Serialize};

/// The names the core registers in `invoke_handler` and the window calls.
pub mod command {
    pub const LOG_UI_ERROR: &str = "log_ui_error";
}

/// The events the core emits to the window.
pub mod event {
    /// Its payload is the id of the [`super::Section`] to show.
    pub const NAVIGATE: &str = "navigate";
}

/// The screens of the window, in sidebar order: the sidebar and the tray menu both iterate [`Section::ALL`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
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
}

impl Section {
    pub const ALL: [Self; 10] = [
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
    ];

    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Errors => "errors",
            Self::Disks => "disks",
            Self::Runners => "runners",
            Self::Sensors => "sensors",
            Self::Startup => "startup",
            Self::Updates => "updates",
            Self::Network => "network",
            Self::Optimize => "optimize",
            Self::Settings => "settings",
        }
    }

    /// The address of the screen: `/` for Overview, `/<id>` for the others.
    #[must_use]
    pub const fn path(self) -> &'static str {
        match self {
            Self::Overview => "/",
            Self::Errors => "/errors",
            Self::Disks => "/disks",
            Self::Runners => "/runners",
            Self::Sensors => "/sensors",
            Self::Startup => "/startup",
            Self::Updates => "/updates",
            Self::Network => "/network",
            Self::Optimize => "/optimize",
            Self::Settings => "/settings",
        }
    }

    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|section| section.id() == text)
    }
}

/// What went wrong inside a command, by the kind the window shows a message for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CommandErrorKind {
    Storage,
    Invalid,
    Io,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandErrorBody {
    pub kind: CommandErrorKind,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogUiErrorArgs {
    pub message: String,
    pub context: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_error_reads_as_kind_and_message() {
        let body: CommandErrorBody =
            serde_json::from_str(r#"{"kind":"storage","message":"locked"}"#).unwrap();
        assert_eq!(body.kind, CommandErrorKind::Storage);
    }

    #[test]
    fn every_section_reads_back_from_its_id() {
        for section in Section::ALL {
            assert_eq!(Section::parse(section.id()), Some(section));
        }
        assert_eq!(Section::parse("reboot"), None);
    }

    #[test]
    fn section_paths_are_unique_and_overview_is_the_root() {
        for (index, section) in Section::ALL.iter().enumerate() {
            for other in &Section::ALL[index + 1..] {
                assert_ne!(section.path(), other.path());
            }
        }
        assert_eq!(Section::Overview.path(), "/");
        for section in Section::ALL.into_iter().skip(1) {
            assert_eq!(section.path(), format!("/{}", section.id()));
        }
    }
}
