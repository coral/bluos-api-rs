
# BluOS API wrappers for Rust

These are ergonomic wrappers around the [BluOS semi-documented API](https://bluos.net/wp-content/uploads/2021/03/Custom-Integration-API-v1.0_March-2021.pdf). It ships with discovery using mDNS so you do not have to mess with finding out what the IP is for your BluOS device.

Why would you want this in Rust? Doesn't it make more sense to do something like this in Python or Node? Who would ever use this in Rust? **GOOD QUESTIONS OFTEN LACKS GOOD ANSWERS**

```rust
use bluos_api_rs::{BluOS, Discovery, Result};

#[tokio::main]
async fn main() -> Result<()> {
    // Connect to the first player found on the network.
    let device = Discovery::discover_one().await?;
    let player = BluOS::from_player(device.into())?;

    let status = player.status().await?;
    println!("Playback state: {:?}", status.state);

    // List the tracks in the play queue.
    for song in player.queue().await?.songs() {
        let song = song?;
        println!("{}", song.title.as_deref().unwrap_or("Unknown title"));
    }

    // Resume playback.
    player.play().await?;
    Ok(())
}
```

If you don't want Discovery & Tokio you can disable the `discover` feature.