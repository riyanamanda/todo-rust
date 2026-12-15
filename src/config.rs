//! Settings read from environment variables and an optional `.env` file.

use anyhow::{Context, Result};
use std::env;

/// Settings the app needs to start, read once at startup.
///
/// Each field comes from the environment variable named in its docs.
#[derive(Clone)]
pub struct Config {
    /// Address the HTTP server listens on, e.g. `127.0.0.1` (`APP_HOST`).
    pub app_host: String,
    /// Port the HTTP server listens on (`APP_PORT`).
    pub app_port: u16,
    /// Postgres host (`DB_HOST`).
    pub db_host: String,
    /// Postgres port (`DB_PORT`).
    pub db_port: u16,
    /// Postgres user (`DB_USERNAME`).
    pub db_username: String,
    /// Postgres password (`DB_PASSWORD`).
    pub db_password: String,
    /// Name of the database to use (`DB_NAME`).
    pub db_name: String,
    /// Most connections the pool may hold at once (`DB_MAX_CONNS`, default 10).
    pub db_max_connections: u32,
}

impl Config {
    /// Reads the `.env` file if there is one, then reads and checks every variable.
    ///
    /// A variable that is already set in the environment wins over the same
    /// variable in `.env`.
    ///
    /// # Errors
    ///
    /// Fails when a required variable is missing, a port or number does not
    /// parse, or `.env` exists but is invalid.
    pub fn load() -> Result<Self> {
        load_dotenv()?;

        Ok(Self {
            app_host: required("APP_HOST")?,
            app_port: required("APP_PORT")?
                .parse()
                .context("APP_PORT must be a number")?,
            db_host: required("DB_HOST")?,
            db_port: required("DB_PORT")?
                .parse()
                .context("DB_PORT must be a number")?,
            db_username: required("DB_USERNAME")?,
            db_password: required("DB_PASSWORD")?,
            db_name: required("DB_NAME")?,
            db_max_connections: optional("DB_MAX_CONNS", "10")
                .parse()
                .context("DB_MAX_CONNS must be a number")?,
        })
    }

    /// Returns the address to listen on, e.g. `127.0.0.1:8080`.
    pub fn app_addr(&self) -> String {
        format!("{}:{}", self.app_host, self.app_port)
    }
}

/// Loads `.env` into the environment when the file exists.
///
/// A missing file is fine; a broken one is an error.
fn load_dotenv() -> Result<()> {
    match dotenvy::dotenv() {
        Ok(_) => Ok(()),
        Err(err) if err.not_found() => Ok(()),
        Err(err) => Err(err).context("invalid .env file"),
    }
}

/// Reads a variable that must be set.
fn required(key: &str) -> Result<String> {
    env::var(key).with_context(|| format!("environment variable `{key}` is not set yet"))
}

/// Reads a variable that may be missing, falling back to `default`.
fn optional(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_string())
}
