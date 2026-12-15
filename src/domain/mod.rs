//! Business domains: categories and todos.
//!
//! Each domain is split into the same four modules:
//!
//! - `handler`: HTTP routes; turns requests into service calls.
//! - `service`: rules and validation; returns [`AppError`](crate::error::AppError).
//! - `repository`: SQL queries, behind a trait so service tests can use a fake.
//! - `model`: the data types the other three pass around.

pub mod category;
pub mod todo;
