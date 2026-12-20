use bluos_api_rs::BluOS;
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let player = BluOS::new(
        std::env::args()
            .nth(1)
            .ok_or_else(|| anyhow::anyhow!("pass a player host"))?,
    )?;
    let status = player.status().await?;
    if let Some(tag) = status.etag {
        println!("{:?}", player.poll_status(&tag, 100).await?.state)
    }
    Ok(())
}
