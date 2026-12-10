//! The Windows-facing side of Vitals: the Windows API, WMI, every started process and every `unsafe` block.
//!
//! Each Windows file carries its own `#![allow(unsafe_code, reason)]`; the workspace keeps `unsafe_code` denied.

#![allow(
    clippy::must_use_candidate,
    clippy::missing_errors_doc,
    reason = "the panel is the only caller of this crate; a dropped result would be its own bug, not an API misuse"
)]

pub mod alerts;
pub mod cleanup;
pub mod disks;
pub mod elevated;
pub mod events;
pub mod instance;
pub mod legacy;
pub mod network;
pub mod optimize;
pub mod process;
pub mod runners;
pub mod scan;
pub mod sensors;
pub mod services;
pub mod shell;
pub mod startup;
pub mod system;
pub mod trust;
pub mod updates;
