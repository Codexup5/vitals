//! The contract between the Vitals core and its window: the command names, their arguments and what they return.
//!
//! Both sides compile these types, so a field renamed on one side is a compile error on the other, not a broken
//! screen. The wire format is JSON with camelCase keys, as Tauri's `invoke` carries it.

pub mod alerts;
pub mod claude;
pub mod disks;
pub mod events;
pub mod local_api;
pub mod network;
pub mod optimize;
pub mod overview;
pub mod runners;
pub mod sensors;
pub mod shell;
pub mod startup;
pub mod updates;

pub use alerts::*;
pub use claude::*;
pub use disks::*;
pub use events::*;
pub use local_api::{ApiHealth, ApiSnapshot, ApiStatus};
pub use network::*;
pub use optimize::*;
pub use overview::*;
pub use runners::*;
pub use sensors::*;
pub use shell::*;
pub use startup::*;
pub use updates::*;

/// The names the core registers in `invoke_handler` and the window calls.
pub mod command {
    pub use crate::alerts::command::*;
    pub use crate::claude::command::*;
    pub use crate::disks::command::*;
    pub use crate::events::command::*;
    pub use crate::network::command::*;
    pub use crate::optimize::command::*;
    pub use crate::overview::command::*;
    pub use crate::runners::command::*;
    pub use crate::sensors::command::*;
    pub use crate::shell::command::*;
    pub use crate::startup::command::*;
    pub use crate::updates::command::*;

    /// Every command the core registers, in the order of `generate_handler!`: the app manifest of the core is built
    /// from it, so a command is allowed to the window exactly when it is listed here.
    pub const ALL: &[&str] = &[
        LOG_UI_ERROR,
        HEALTH_OVERVIEW,
        HEALTH_EVENTS,
        MINIDUMPS,
        REVEAL_MINIDUMP,
        DISKS_OVERVIEW,
        SCAN_START,
        SCAN_STATUS,
        REVEAL_PATH,
        CLEANUP_PREVIEW,
        CLEANUP_RUN,
        UPDATES_STATUS,
        UPDATES_CHECK,
        UPDATES_RUN,
        UPDATES_TOOLS,
        OPEN_UPDATE_TOOL,
        RUNNERS_PRESENT,
        RUNNERS_OVERVIEW,
        MODE_START,
        MODE_STATUS,
        NETWORK_OVERVIEW,
        NETWORK_PROBE,
        DEVICES_OVERVIEW,
        DEVICES_SCAN,
        SPEED_TEST_START,
        SPEED_TEST_STATUS,
        STARTUP_OVERVIEW,
        STARTUP_SET,
        SERVICES_OVERVIEW,
        SERVICE_SET,
        ALERTS_STATUS,
        ALERTS_SAVE_BOT,
        ALERTS_IMPORT_LEGACY,
        ALERTS_FORGET_BOT,
        ALERTS_TEST,
        ALERTS_SET_SENDING,
        CLAUDE_STATUS,
        CLAUDE_CONNECT,
        SENSORS_LIVE,
        SENSORS_HISTORY,
        AUTOSTART_STATUS,
        AUTOSTART_SET,
        OPTIMIZE_OVERVIEW,
        OPTIMIZE_PREVIEW,
        OPTIMIZE_APPLY,
        OPTIMIZE_JOURNAL,
        OPTIMIZE_REVERT,
        EXPLORER_RESTART,
        OVERVIEW,
    ];
}
