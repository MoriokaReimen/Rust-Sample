use tracing::{debug, error, info, span, warn, Level};
use tracing_subscriber;

fn main() {
    tracing_subscriber::fmt::init();
    info!("Hello from info");
    println!("Hello, world!");
}
