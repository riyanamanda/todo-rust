//! Wrappers that shape successful JSON responses.

use serde::Serialize;

/// Wraps a payload as `{"data": ...}`.
///
/// [`Page`](crate::pagination::Page) uses the same `data` key, so clients
/// always find the payload in the same place.
#[derive(Debug, Serialize)]
pub struct Data<T> {
    /// The resource, or list of resources, being returned.
    pub data: T,
}
