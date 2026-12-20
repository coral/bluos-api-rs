use bluos_api_rs::{protocol::*, *};
#[test]
fn player_fixtures() -> Result<()> {
    macro_rules! fixture {
        ($req:expr,$name:literal) => {
            $req.decode(Response::ok(include_str!(concat!(
                "fixtures/",
                $name,
                ".xml"
            ))))?
        };
    }
    let status = fixture!(status(), "Status");
    assert!(status.is_stream());
    assert_eq!(status.state, Some(State::Stream));
    assert!(
        fixture!(sync_status(), "SyncStatus")
            .flag("initialized")?
            .unwrap()
    );
    assert!(fixture!(volume(), "Volume").level.is_some());
    let q = fixture!(queue(), "Playlist");
    assert_eq!(q.modified, None);
    assert_eq!(q.songs().count(), 2);
    assert_eq!(q.songs().next().unwrap()?.quality.as_deref(), Some("cd"));
    let menu = fixture!(browse(None), "Browse");
    assert_eq!(menu.sid, None);
    assert!(menu.entries().nth(1).unwrap()?.play_url.is_some());
    assert!(
        fixture!(inputs(), "RadioBrowse")
            .sources()
            .next()
            .unwrap()?
            .url
            .is_some()
    );
    assert!(
        fixture!(presets(), "Presets")
            .presets()
            .next()
            .unwrap()?
            .image
            .is_some()
    );
    assert_eq!(fixture!(alarms(), "Alarms").alarms().count(), 0);
    assert!(
        fixture!(ui_configuration(), "Configuration")
            .items("item")
            .count()
            > 5
    );
    Ok(())
}
#[test]
fn wire_values() -> Result<()> {
    assert_eq!(
        browse(Some("A&B +é%20")).encode()?.path,
        "/Browse?key=A%26B+%2B%C3%A9%2520"
    );
    assert_eq!(
        play_input("Capture%3Ahw%3A1%2C0").encode()?.path,
        "/Play?url=Capture%3Ahw%3A1%2C0"
    );
    assert_eq!(
        preset(PresetSelection::Next).encode()?.path,
        "/Preset?id=%2B1"
    );
    assert_eq!(
        set_group_volume(20, true).encode()?.path,
        "/Volume?level=20&tell_slaves=1"
    );
    assert_eq!(mute(true).encode()?.path, "/Volume?mute=1");
    assert_eq!(adjust_db(-2.).encode()?.path, "/Volume?db=-2");
    assert_eq!(
        select_input(Input::Spdif, 2).encode()?.path,
        "/Play?inputTypeIndex=spdif-2"
    );
    assert_eq!(seek(55, Some(4)).encode()?.path, "/Play?seek=55&id=4");
    assert_eq!(repeat(Repeat::Off).encode()?.path, "/Repeat?state=2");
    assert_eq!(
        add_players(&[
            "192.0.2.1:11000".parse().unwrap(),
            "192.0.2.2:11010".parse().unwrap()
        ])
        .encode()?
        .path,
        "/AddSlave?slaves=192.0.2.1%2C192.0.2.2&ports=11000%2C11010"
    );
    assert_eq!(
        artwork("/Artwork?id=1").encode()?.path,
        "/Artwork?id=1&followRedirects=1"
    );
    assert_eq!(reboot().encode()?.body, b"yes=1");
    assert_eq!(
        add_share("a", "b", "&").encode()?.body,
        b"sharename=a&username=b&password=%26"
    );
    assert_eq!(poll_status("x", 100).encode()?.timeout.as_secs(), 110);
    assert!(poll_status("", 5).encode().is_err());
    assert!(set_volume(101).encode().is_err());
    assert!(queue_page(3, 2).encode().is_err());
    assert!(add_players(&[]).encode().is_err());
    assert!(action("//other/path").encode().is_err());
    Ok(())
}
#[test]
fn variant_responses() -> Result<()> {
    let status=Status::decode(br#"<status><streamUrl/><state>buffering</state><battery level="65"/><actions><action name="skip" url="/Action?skip=1&amp;x=2"/></actions></status>"#)?;
    assert!(status.is_stream());
    assert_eq!(status.state, Some(State::Unknown("buffering".into())));
    assert_eq!(status.battery()?.unwrap().level, Some(65));
    assert_eq!(
        status
            .streaming_actions()
            .next()
            .unwrap()?
            .advertised("url")?
            .encode()?
            .path,
        "/Action?skip=1&x=2"
    );
    let browse=Browse::decode(br#"<browse><category><item text="A &amp; B"><contextMenu><item actionURL="/Add"/></contextMenu></item></category></browse>"#)?;
    let item = browse
        .categories()
        .next()
        .unwrap()?
        .entries()
        .next()
        .unwrap()?;
    assert_eq!(item.text.as_deref(), Some("A & B"));
    assert_eq!(
        item.context_menu().next().unwrap().get("actionURL"),
        Some("/Add")
    );
    assert_eq!(
        Playlist::decode(b"<playlist><length>42</length></playlist>")?.length,
        Some(42)
    );
    assert_eq!(
        Volume::decode(b"<volume muteDb=\"-12.5\">-1</volume>")?.level,
        Some(-1)
    );
    assert_eq!(IrCode::decode(b"<IRCodes>na</IRCodes>")?.0, None);
    assert!(matches!(
        PresetResult::decode(b"<state>stream</state>")?,
        PresetResult::Playing(_)
    ));
    assert_eq!(Reply::decode(b"")?, Reply::Empty);
    assert!(
        matches!(Element::parse(b"<error><message>oops</message><detail>a</detail></error>"),Err(Error::Player{details,..}) if details==["a"])
    );
    assert!(Status::decode(b"<status>").is_err());
    assert!(Status::decode(b"<other/>").is_err());
    assert!(Status::decode(b"<status><volume>oops</volume></status>").is_err());
    assert!(matches!(
        protocol::status().decode(Response {
            status: 503,
            ..Response::ok("")
        }),
        Err(Error::Http(503))
    ));
    Ok(())
}
#[test]
fn reexported_codec() -> lsdp::Result<()> {
    let query = lsdp::QueryMessage::new(vec![lsdp::ClassID::Player]);
    let packet = lsdp::Packet::new(query.into());
    assert_eq!(lsdp::Packet::decode(&packet.bytes()?)?, packet);
    Ok(())
}

#[test]
fn bind_service_template() -> Result<()> {
    let template=Element::parse(br#"<request url="/Add"><requestParameter>playnow=1</requestParameter><requestItemParameter name="name" source="playlist"/><requestItemParameter name="id" optional="true"/></request>"#)?;
    let item = Element::parse(br#"<item playlist="A &amp; B"/>"#)?;
    assert_eq!(
        template.bind(&item)?.encode()?.path,
        "/Add?playnow=1&name=A+%26+B"
    );
    assert!(template.bind(&Element::default()).is_err());
    Ok(())
}
