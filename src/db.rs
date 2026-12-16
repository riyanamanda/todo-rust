//! Postgres connection pool, migrations and helpers for reading database errors.

use std::time::Duration;

use anyhow::{Context, Result};
use sqlx::PgPool;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

use crate::config::Config;

/// Opens a connection pool to the database described by `config`.
///
/// Waiting for a connection, at startup or later for a query, gives up
/// after 5 seconds.
///
/// # Errors
///
/// Fails when the database cannot be reached or rejects the login.
pub async fn connect(config: &Config) -> Result<PgPool> {
    let options = PgConnectOptions::new()
        .host(&config.db_host)
        .port(config.db_port)
        .username(&config.db_username)
        .password(&config.db_password)
        .database(&config.db_name)
        .options([("statement_timeout", "30s")]);

    PgPoolOptions::new()
        .max_connections(config.db_max_connections)
        .acquire_timeout(Duration::from_secs(5))
        .connect_with(options)
        .await
        .with_context(|| {
            format!(
                "failed to connect to database `{}` at {}:{}",
                config.db_name, config.db_host, config.db_port
            )
        })
}

/// Runs the files in `migrations/` that the database has not run yet.
///
/// The files are embedded into the binary at compile time, so the server
/// does not need the folder when it runs.
///
/// # Errors
///
/// Fails when a migration's SQL fails, or when a migration that already ran
/// was edited or removed afterwards.
pub async fn migrate(db: &PgPool) -> Result<()> {
    sqlx::migrate!()
        .run(db)
        .await
        .context("failed to run database migrations")
}

/// Returns `true` when `err` comes from a `UNIQUE` constraint, e.g. a duplicate name.
pub fn is_unique_violation(err: &sqlx::Error) -> bool {
    err.as_database_error()
        .is_some_and(|db_err| db_err.is_unique_violation())
}

/// Returns `true` when `err` comes from a `FOREIGN KEY` constraint.
///
/// For example: a todo that points to a missing category, or deleting a
/// category that todos still use.
pub fn is_foreign_key_violation(err: &sqlx::Error) -> bool {
    err.as_database_error()
        .is_some_and(|db_err| db_err.is_foreign_key_violation())
}
