#[tokio::main]
async fn main() -> anyhow::Result<()> {
    use anyhow::Context;
    use bluos_api_rs::{BluOS, Discovery};

    // Find the first device in our network
    let device = Discovery::discover_one().await.context("discover_one")?;

    // Create a new BluOS device from the discovered address
    let bluos = BluOS::new_from_discovered(device).context("new_from_discovered")?;
    println!("discovered: {bluos:?}");

    // Print the status
    let status = bluos.status().await.context("status")?;
    dbg!(status);

    // List items in the play queue
    println!("Queue:");
    let playlist = bluos.queue(None).await.context("queue")?;
    for n in playlist.entries {
        println!("{}", n.title.unwrap_or_default());
    }
    println!();

    println!("Browse:");
    let browse = bluos.browse(None).await.context("browse")?;
    for item in browse.items {
        println!("{} ({:?})", item.text.unwrap_or_default(), item.item_type);
        if let Some(key) = item.browse_key.as_deref() {
            for item in bluos.browse(Some(key)).await?.items {
                println!("  {}", item.text.unwrap_or_default());
            }
        }
    }

    // Resume playback
    // bluos.play().await?;

    Ok(())
}
