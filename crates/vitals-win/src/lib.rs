//! The Windows-facing side of Vitals: the Windows API, WMI, every started process and every `unsafe` block.
//!
//! Each Windows file carries its own `#![allow(unsafe_code, reason)]`; the workspace keeps `unsafe_code` denied.

#![allow(
    clippy::must_use_candidate,
    clippy::missing_errors_doc,
    reason = "the panel is the only caller of this crate; a dropped result would be its own bug, not an API misuse"
)]

#[cfg(windows)]
pub mod alerts;
pub mod cleanup;
#[cfg(windows)]
pub mod disks;
pub mod elevated;
#[cfg(windows)]
pub mod events;
pub mod instance;
pub mod legacy;
#[cfg(windows)]
pub mod network;
#[cfg(windows)]
pub mod optimize;
pub mod process;
pub mod runners;
pub mod scan;
#[cfg(windows)]
pub mod sensors;
#[cfg(windows)]
pub mod services;
pub mod shell;
#[cfg(windows)]
pub mod startup;
#[cfg(windows)]
pub mod system;
#[cfg(windows)]
pub mod trust;
#[cfg(windows)]
pub mod updates;
