use bluos_api_rs::*;

macro_rules! fixture {
    ($ty:ty, $name:literal) => {
        <$ty>::decode(include_bytes!(concat!("fixtures/", $name, ".xml")))?
    };
}

#[test]
fn library_pages_and_nested_results() -> Result<()> {
    let search = fixture!(LibrarySearch, "Search");
    let artist = fixture!(Artists, "Artists");
    assert_eq!(
        search.artists.unwrap().entries[0].name,
        artist.entries[0].name
    );
    let albums = fixture!(Albums, "Albums");
    let nested = search.albums.unwrap();
    let album = &albums.entries[0];
    assert_eq!(album.artist.as_deref(), Some("1"));
    assert_eq!(album.tracks, Some(9));
    assert_eq!(nested.entries[0].title, album.title);
    assert_eq!(nested.entries[0].artist, album.artist);
    assert!(nested.entries[0].cover.is_some());
    assert_eq!(search.songs.unwrap().entries[0].disc.as_deref(), Some("1"));
    let songs = fixture!(Songs, "Songs");
    assert_eq!(songs.entries[0].song_id.as_deref(), Some("sample"));
    assert_eq!(songs.entries[0].duration_seconds, Some(223));
    assert_eq!(
        songs.entries[0].audio_quality,
        Some(Quality::Bitrate(211000))
    );
    assert_eq!(songs.entries[1].audio_quality, Some(Quality::Cd));
    let queue = Song::decode(br#"<song songid="abc" quality="future" extension="yes"/>"#)?;
    assert_eq!(queue.song_id.as_deref(), Some("abc"));
    assert_eq!(queue.audio_quality, Some(Quality::Unknown("future".into())));
    assert_eq!(queue.raw.get("extension"), Some("yes"));
    assert_eq!(fixture!(Folders, "Folders").folders, ["sample"]);
    assert_eq!(
        fixture!(Playlists, "Playlists").entries[0]
            .service
            .as_deref(),
        Some("LocalMusic")
    );
    let options = fixture!(PlaylistOptions, "PlaylistOptions");
    assert_eq!(options.parameters, ["sample"]);
    assert!(options.groups[0].entries.is_empty());
    Ok(())
}

#[test]
fn ui_and_device_trees() -> Result<()> {
    let queue = fixture!(UiQueue, "Queue");
    assert_eq!(queue.modified, Some(false));
    assert_eq!(queue.entries[0].duration.as_deref(), Some("22:43"));
    assert!(queue.entries[0].context_menu.is_some());
    assert_eq!(queue.entries[0].children[0].kind, UiKind::NowPlayingMatch);
    let menu = fixture!(ContextMenu, "ContextMenu");
    let action = menu.entries[0].action.as_ref().unwrap();
    assert_eq!(action.refresh_screen, Some(true));
    assert_eq!(action.request()?.encode()?.path, "/example");
    let screen = fixture!(Screen, "Sources");
    assert!(
        screen
            .sections
            .iter()
            .any(|s| s.kind == UiKind::Row && !s.children.is_empty())
    );
    let settings = fixture!(Settings, "AudioSettings");
    assert!(
        settings
            .groups
            .iter()
            .flat_map(|g| &g.settings)
            .flat_map(|s| &s.options)
            .any(|v| v.min == Some(-80.0))
    );
    assert_eq!(
        fixture!(Shares, "Shares").entries[0].name.as_deref(),
        Some("sample")
    );
    let service=Service::decode(br#"<service><request url="/Add"><requestParameter>playnow=1</requestParameter><requestItemParameter name="id" source="key"/></request></service>"#)?;
    let request = &service.requests[0];
    assert!(request.bind(&Element::default()).is_err());
    assert_eq!(
        request
            .bind(&Element::parse(br#"<item key="a b"/>"#)?)?
            .encode()?
            .path,
        "/Add?playnow=1&id=a+b"
    );
    Ok(())
}

#[test]
fn controller_response_variants() -> Result<()> {
    let devices=BluetoothDevices::decode(br#"<btdevices connecting="0"><device paired="1" connected="true" connecting="false"/></btdevices>"#)?;
    assert_eq!(devices.connecting, Some(false));
    assert_eq!(devices.devices[0].connected, Some(true));
    let players = UnpairedPlayers::decode(
        br#"<unpairedSlaves><unpairedSlave modelName="Speaker" pairUrl="/pair"/></unpairedSlaves>"#,
    )?;
    assert_eq!(players.players[0].pair_url.as_deref(), Some("/pair"));
    let volume =
        SlaveVolume::decode(br#"<slaveVolume min="-80" max="0" step="0.5">-21.5</slaveVolume>"#)?;
    assert_eq!(volume.db, Some(-21.5));
    assert_eq!(volume.step, Some(0.5));
    assert_eq!(
        ActionResult::decode(br#"<love skip="1">false</love>"#)?,
        ActionResult::Love {
            liked: false,
            skip: true
        }
    );
    let Update::Updated(list) = Update::<Alarms>::decode(
        br#"<alarms><alarm enable="1" fadein="0" canShuffle="true"/></alarms>"#,
    )?
    else {
        panic!("expected an updated alarm list")
    };
    assert_eq!(list.alarms().next().unwrap()?.enabled, Some(true));
    assert_eq!(Update::<Alarms>::decode(b" ")?, Update::Empty);
    assert!(matches!(
        Update::<Alarms>::decode(b"<ok/>")?,
        Update::Other(Reply::Xml(_))
    ));
    assert!(Update::<Alarms>::decode(b"<error>failed</error>").is_err());
    assert!(Update::<Alarms>::decode(br#"<alarms supportsEndTime="maybe"/>"#).is_err());
    Ok(())
}

#[test]
fn legacy_radio_and_audio_modes() -> Result<()> {
    let radio=Radio::decode(br#"<radiotime><category text="Jazz"><item guide_id="s1" text="Station"/></category></radiotime>"#)?;
    let category = radio.categories().next().unwrap()?;
    assert_eq!(
        category.sources().next().unwrap()?.guide_id.as_deref(),
        Some("s1")
    );
    let modes = AudioModes::decode(
        br#"<audiomode volMin="-90" canFixVolume="false" bluetoothAutoplay="1" crossover=""/>"#,
    )?;
    assert_eq!(modes.volume_min, Some(-90.0));
    assert_eq!(modes.bluetooth_autoplay, Some(true));
    assert!(modes.crossover.is_none());
    Ok(())
}

#[test]
fn sync_status_distinguishes_zone_members_from_flags() -> Result<()> {
    let sync = SyncStatus::decode(
        br#"<SyncStatus zoneMaster="true" managedZoneSlave="false">
        <zoneSlave id="a" channelMode="left" port="11000"/>
        <zoneSlave id="b" channelMode="right" port="11000"/>
        <zoneOptions multi="true"><option canHaveCentre="true">group</option></zoneOptions>
        <bluetoothOutput name="Phones" codec="AAC"/>
        <slaveVolume step="0.5">-12</slaveVolume>
    </SyncStatus>"#,
    )?;
    let members = sync.zone_slaves().collect::<Result<Vec<_>>>()?;
    assert_eq!(members.len(), 2);
    assert_eq!(members[1].channel_mode.as_deref(), Some("right"));
    assert_eq!(sync.managed_zone_slave, Some(false));
    assert_eq!(sync.bluetooth_output.unwrap().codec.as_deref(), Some("AAC"));
    assert_eq!(
        sync.zone_options.unwrap().options[0].can_have_centre,
        Some(true)
    );
    assert_eq!(sync.slave_volume.unwrap().db, Some(-12.0));
    Ok(())
}
