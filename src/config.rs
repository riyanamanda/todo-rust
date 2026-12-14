use anyhow::{Context, Result};
use std::env;

#[derive(Clone)]
pub struct Config {
    pub app_host: String,
    pub app_port: u16,
    pub db_host: String,
    pub db_port: u16,
    pub db_username: String,
    pub db_password: String,
    pub db_name: String,
    pub db_max_connections: u32,
}

impl Config {
    // Read .env file if any, then read and validate all variables.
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

    // server address, example: 127.0.0.1:8080
    pub fn app_addr(&self) -> String {
        format!("{}:{}", self.app_host, self.app_port)
    }
}

// load .env when it exists: a missing file is fine, a broken one is not
fn load_dotenv() -> Result<()> {
    match dotenvy::dotenv() {
        Ok(_) => Ok(()),
        Err(err) if err.not_found() => Ok(()),
        Err(err) => Err(err).context("invalid .env file"),
    }
}

// read a variable that must be set
fn required(key: &str) -> Result<String> {
    env::var(key).with_context(|| format!("environment variable `{key}` is not set yet"))
}

// read a variable that may be missing, falling back to a default
fn optional(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_string())
}
