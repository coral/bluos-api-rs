use bluos_api_rs::BlockingBluOS;
fn main() -> anyhow::Result<()> {
    let host = std::env::args()
        .nth(1)
        .ok_or_else(|| anyhow::anyhow!("pass a player host"))?;
    let player = BlockingBluOS::new(host)?;
    println!("{:?}", player.sync_status()?.model_name);
    Ok(())
}
