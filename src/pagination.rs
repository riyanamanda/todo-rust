//! Listing one page at a time: query parameters in, `{"data", "meta"}` out.

use serde::{Deserialize, Serialize};
use validator::Validate;

/// Which page the client asks for, read from e.g. `?page=2&per_page=20`.
///
/// Both parameters are optional: the default is page 1 with 20 items.
#[derive(Debug, Deserialize, Validate)]
pub struct Pagination {
    /// Page number, starting at 1.
    #[serde(default = "default_page")]
    #[validate(range(min = 1, message = "must be at least 1"))]
    pub page: i64,
    /// Items per page, from 1 to 100.
    #[serde(default = "default_per_page")]
    #[validate(range(min = 1, max = 100, message = "must be between 1 and 100"))]
    pub per_page: i64,
}

/// Page used when `page` is missing.
fn default_page() -> i64 {
    1
}

/// Page size used when `per_page` is missing.
fn default_per_page() -> i64 {
    20
}

impl Pagination {
    /// Returns how many rows to skip before this page starts.
    pub fn offset(&self) -> i64 {
        // saturating: a huge page number gives an empty page instead of an overflow
        (self.page - 1).saturating_mul(self.per_page)
    }
}

/// One page of results, sent as `{"data": [...], "meta": {...}}`.
#[derive(Debug, Serialize)]
pub struct Page<T> {
    /// The items on this page.
    pub data: Vec<T>,
    /// Where this page sits in the whole list.
    pub meta: PageMeta,
}

/// Paging info a client needs to show "page 2 of 5" or a "next" button.
#[derive(Debug, Serialize)]
pub struct PageMeta {
    /// Current page number, starting at 1.
    pub page: i64,
    /// Items per page.
    pub per_page: i64,
    /// Number of items in the whole list, across all pages.
    pub total: i64,
    /// Number of pages; `0` when the list is empty.
    pub total_pages: i64,
}

impl<T> Page<T> {
    /// Builds a page from its items, the request's `pagination` and the
    /// `total` number of matching items.
    ///
    /// `total_pages` is rounded up: 41 items at 20 per page give 3 pages.
    pub fn new(data: Vec<T>, pagination: &Pagination, total: i64) -> Self {
        Self {
            data,
            meta: PageMeta {
                page: pagination.page,
                per_page: pagination.per_page,
                total,
                total_pages: (total + pagination.per_page - 1) / pagination.per_page,
            },
        }
    }
}
