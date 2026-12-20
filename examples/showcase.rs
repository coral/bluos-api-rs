use bluos_api_rs::{BluOS, Discovery};
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let player = BluOS::from_player(Discovery::discover_one().await?.into())?;
    println!("{:?}", player.status().await?.state);
    for song in player.queue_page(0, 9).await?.songs() {
        println!("{:?}", song?.title)
    }
    Ok(())
}
