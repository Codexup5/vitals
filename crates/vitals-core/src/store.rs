//! What a storage port fails with: the text of the database error, kept as it was.

/// The failure of a storage port; the store that implements it maps its own error into this one.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct StoreError(pub String);

/// The panel's settings and the memory of the alerts, as key and text.
pub trait Settings {
    /// The text kept under `key`, none when nothing was saved.
    fn setting(&self, key: &str) -> Result<Option<String>, StoreError>;
}
