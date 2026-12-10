use tracing_subscriber::EnvFilter;

use tracing::debug;

fn main() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("debug"));

    tracing_subscriber::fmt().with_env_filter(filter).init();

    debug!("test debug");
}
