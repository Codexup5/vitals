//! The Vitals storage: the SQLite schema, the queries, the import of the health log and the impls of the storage
//! ports of `vitals-core`.

#![forbid(unsafe_code)]
#![allow(
    clippy::must_use_candidate,
    clippy::missing_errors_doc,
    reason = "the panel is the only caller of this crate; a dropped result would be its own bug, not an API misuse"
)]
