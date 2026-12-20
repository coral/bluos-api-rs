#![cfg(all(feature = "async", feature = "blocking"))]
use bluos_api_rs::*;
#[tokio::test]
#[ignore = "requires BLUOS_HOST and a compatible player"]
async fn read_only() -> Result<()> {
    let host = std::env::var("BLUOS_HOST").expect("BLUOS_HOST");
    let p = BluOS::new(&host)?;
    let b = BlockingBluOS::new(&host)?;
    assert!(p.status().await?.etag.is_some());
    assert!(b.sync_status()?.model.is_some());
    assert!(p.volume().await?.level.is_some());
    b.queue_summary()?;
    for s in p.queue_page(0, 1).await?.songs() {
        s?;
    }
    for preset in b.presets()?.presets() {
        preset?;
    }
    for item in p.browse(None).await?.entries() {
        item?;
    }
    b.inputs()?;
    p.settings().await?;
    b.expanded_settings()?;
    p.input_settings().await?;
    b.settings_menu("audio", 36)?;
    for entry in p.services().await?.services() {
        entry?;
    }
    b.playlist_options(&[])?;
    b.shares()?;
    b.radio_browse(&[])?;
    p.alarms().await?;
    b.version()?;
    p.git_version().await?;
    b.ir_codes()?;
    p.last_scan_code().await?;
    b.ui_configuration()?;
    p.home().await?;
    b.sources()?;
    p.ui_presets().await?;
    b.ui_queue(0, 1)?;
    p.now_playing_menu().await?;
    b.queue_item_menu(0)?;
    p.recently_played().await?;
    b.ui_search()?;
    p.news().await?;
    b.favourites()?;
    let page = &[("start", "0"), ("end", "1")];
    p.artists(page).await?;
    b.albums(page)?;
    let songs = p.songs(page).await?;
    if let Some(artist) = songs.entries.iter().find_map(|s| s.artist.as_deref()) {
        let filter = &[("artist", artist), ("start", "0"), ("end", "2")];
        p.artists(filter).await?;
        b.albums(filter)?;
        p.library_search(&[("expr", artist), ("start", "0"), ("end", "2")])
            .await?;
    }
    b.library_playlists(page)?;
    b.genres(page)?;
    p.composers(page).await?;
    b.folders(page)?;
    p.playlists(&[]).await?;
    b.web_home(1)?;
    p.diagnostics().await?;
    Ok(())
}
#[cfg(feature = "discover")]
#[tokio::test]
#[ignore = "requires BLUOS_HOST on the local network"]
async fn discovery() {
    let host = std::env::var("BLUOS_HOST").unwrap();
    let check = |mdns: bool, host: String| async move {
        let mut events = Discovery {
            mdns,
            lsdp: !mdns,
            ..Discovery::default()
        }
        .discover();
        tokio::time::timeout(std::time::Duration::from_secs(75), async {
            while let Some(event) = events.recv().await {
                if let Ok(discover::Event::Added(device)) = event.inspect_err(|e| eprintln!("{e}"))
                    && device.hostname == host
                {
                    return true;
                }
            }
            false
        })
        .await
        .unwrap_or(false)
    };
    let (mdns, lsdp) = tokio::join!(check(true, host.clone()), check(false, host));
    eprintln!("matched player mdns={mdns} lsdp={lsdp}");
    assert!(mdns || lsdp);
}
