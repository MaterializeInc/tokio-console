use std::time::Duration;
use tokio::{fs, task, time};
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let cwd = fs::canonicalize(".").await?;
    let addr = cwd.join("console-server");
    console_subscriber::ConsoleLayer::builder()
        .server_addr(&*addr)
        .init();
    info!(
        "listening for console connections at file://localhost{}",
        addr.display()
    );
    task::Builder::default()
        .name("sleepy")
        .spawn(async move { time::sleep(Duration::from_secs(90)).await })
        .unwrap()
        .await?;

    Ok(())
}
