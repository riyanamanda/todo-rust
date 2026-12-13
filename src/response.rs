use serde::Serialize;

// Wraps a single resource as {"data": ...}, the same key a Page uses for lists.
#[derive(Debug, Serialize)]
pub struct Data<T> {
    pub data: T,
}
