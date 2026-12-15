//! Log output setup.

use tracing_subscriber::EnvFilter;

/// Starts writing logs to stdout.
///
/// Two environment variables control it:
///
/// - `APP_LOG` picks what to show, e.g. `debug` or `todo_app=debug,sqlx=warn`.
///   When it is missing or invalid, `info` is used.
/// - `APP_LOG_FORMAT=json` writes one JSON object per line, for log
///   collectors. Any other value writes text that is easy to read in a terminal.
///
/// # Panics
///
/// Panics if logging was already set up, e.g. when called twice.
pub fn init() {
    let filter = EnvFilter::try_from_env("APP_LOG").unwrap_or_else(|_| EnvFilter::new("info"));
    let builder = tracing_subscriber::fmt().with_env_filter(filter);

    // json for log collectors, text for reading in a terminal
    match std::env::var("APP_LOG_FORMAT").as_deref() {
        Ok("json") => builder.json().flatten_event(true).init(),
        _ => builder.init(),
    }
}
