//! A REST API for todos, grouped into categories, stored in Postgres.
//!
//! Each domain module is split into the same layers:
//! handler (HTTP) → service (rules and validation) → repository (SQL).
//! [`app::build`] wires them together into one router.

pub mod app;
pub mod config;
pub mod db;
pub mod logging;
pub mod shutdown;

mod domain;
mod error;
mod health;
mod http;
mod pagination;
mod state;
