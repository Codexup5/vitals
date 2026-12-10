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
    pub use crate::runners::command::*;
    pub use crate::sensors::command::*;
    pub use crate::shell::command::*;
    pub use crate::startup::command::*;
    pub use crate::updates::command::*;
}
