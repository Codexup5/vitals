//! The Vitals domain: types, pure functions, error enums, the ports the other crates implement, and the logic over
//! them.
//!
//! It names no Windows API, no database and no window toolkit, starts no process and holds no `unsafe`; the layers
//! test of the panel pins that.

#![forbid(unsafe_code)]
#![allow(
    clippy::must_use_candidate,
    clippy::missing_errors_doc,
    reason = "the panel is the only caller of this crate; a dropped result would be its own bug, not an API misuse"
)]

pub mod alerts;
pub mod disks;
pub mod dumps;
pub mod events;
pub mod network;
pub mod optimize;
pub mod overview;
pub mod runners;
pub mod sensors;
pub mod services;
pub mod startup;
pub mod store;
pub mod system;
pub mod trend;
pub mod trust;
pub mod updates;
pub mod usage;
