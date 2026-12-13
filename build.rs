// sqlx::migrate!() embeds ./migrations at compile time, but cargo only rebuilds when
// Rust files change. This makes a new or edited migration trigger a rebuild too.
fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
