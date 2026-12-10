//! What a storage port fails with: the text of the database error, kept as it was.

/// The failure of a storage port; the store that implements it maps its own error into this one.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct StoreError(pub String);
