# BluOS 2.0 coverage

All listed HTTP operations have synchronous constructors under `protocol`, synchronous methods on `Client<T>` (including `BlockingBluOS`) and async methods on `BluOS`. Use `execute` with a customized request for optional parameters. The protocol-only build uses `std` and requires no runtime. See the [examples](examples).

**Evidence** comes from the BluOS Custom Integration API v1.7 section numbers, the installed Controller 4.18.1, a C388 on firmware 4.18.26 and [BluShell](https://github.com/albertony/blushell). The original 1.1.3 crate had partial coverage of operations marked baseline. This is a breaking release.

**Checks** include a local HTTP mock for each operation. Live means the Rust client decoded a read-only response. Probe means the endpoint was checked separately. Mock alone does not establish firmware support or confirm a write. Player paths start on 11000, admin on 80, library on 11004. Settings redirects to 11001. Ports are configurable on `Player`.

`Element` exposes text, attributes and ordered children, with helpers for nested data. `Reply` handles empty, XML and text acknowledgements. For arbitrary bytes use `protocol::raw`. Supply raw query values to `params` and keep keys opaque. A player-provided URI with its own query is already encoded. Calls such as `action`, `cycle_sleep`, reboot, setup and upgrades can change player state even when the HTTP method is GET.

Library pages expose typed `.entries`. Search results group pages by media type. Screens expose ordered `.sections` with nested actions, and settings expose `.groups` with typed options. XML models retain the original `.raw` tree for firmware extensions. `Update<T>` distinguishes an updated resource, an empty response and an alternate acknowledgement. These return types change the 2.0.0 API.

The C388 returned no audio-mode data and rejected the legacy radio queries. The models use BluShell samples for [audio modes](https://github.com/albertony/blushell/blob/master/Samples/audiomodes.xml), [radio presets](https://github.com/albertony/blushell/blob/master/Samples/RadioPresets.xml) and [radio search](https://github.com/albertony/blushell/blob/master/Samples/RadioSearch_expr_Bon.xml). Bluetooth device lists, unpaired players and slave volume fields follow Controller 4.18.1. These shapes still need verification on compatible hardware.

## §2 Status and synchronization

| Rust operation | Route | Response | vs 1.1.3 | Check |
|---|---|---|---|---|
| `status()` | `/Status` | `Status` | baseline | live |
| `poll_status(etag, seconds)` | `/Status` | `Status` | new | mock |
| `sync_status()` | `/SyncStatus` | `SyncStatus` | new | live |
| `poll_sync_status(etag, seconds)` | `/SyncStatus` | `SyncStatus` | new | mock |

## §3 Volume and mute

| Rust operation | Route | Response | vs 1.1.3 | Check |
|---|---|---|---|---|
| `set_group_volume(level, all)` | `/Volume` | `Volume` | new | mock |
| `mute_group(muted, all)` | `/Volume` | `Volume` | new | mock |
| `adjust_group_db(db, all)` | `/Volume` | `Volume` | new | mock |
| `set_group_db(db, all)` | `/Volume` | `Volume` | new | mock |
| `volume()` | `/Volume` | `Volume` | new | live |
| `poll_volume(etag, seconds)` | `/Volume` | `Volume` | new | mock |
| `set_volume(level)` | `/Volume` | `Volume` | new | mock |
| `set_db(db)` | `/Volume` | `Volume` | new | mock |
| `adjust_db(delta)` | `/Volume` | `Volume` | new | mock |
| `mute(muted)` | `/Volume` | `Volume` | new | mock |

## §4 Playback and streaming actions

| Rust operation | Route | Response | vs 1.1.3 | Check |
|---|---|---|---|---|
| `play()` | `/Play` | `Playback` | baseline | mock |
| `seek(seconds, id)` | `/Play` | `Playback` | baseline | mock |
| `play_url(url)` | `/Play` | `Playback` | new | mock |
| `pause()` | `/Pause` | `Playback` | baseline | mock |
| `toggle_pause()` | `/Pause?toggle=1` | `Playback` | baseline | mock |
| `stop()` | `/Stop` | `Playback` | baseline | mock |
| `skip()` | `/Skip` | `TrackId` | baseline | mock |
| `back()` | `/Back` | `TrackId` | baseline | mock |
| `shuffle(enabled)` | `/Shuffle` | `Playlist` | baseline | mock |
| `repeat(mode)` | `/Repeat` | `Playlist` | baseline | mock |
| `action(uri)` | `advertised URI` | `ActionResult` | new | mock |

## §5 Play queue

| Rust operation | Route | Response | vs 1.1.3 | Check |
|---|---|---|---|---|
| `queue()` | `/Playlist` | `Playlist` | baseline | mock |
| `queue_summary()` | `/Playlist?length=1` | `Playlist` | new | live |
| `queue_page(start, end)` | `/Playlist` | `Playlist` | baseline | live |
| `delete_track(id)` | `/Delete` | `Deleted` | baseline | mock |
| `move_track(old, new)` | `/Move` | `Moved` | new | mock |
| `clear_queue()` | `/Clear` | `Playlist` | baseline | mock |
| `save_queue(name)` | `/Save` | `Saved` | new | mock |

## §6 Presets

| Rust operation | Route | Response | vs 1.1.3 | Check |
|---|---|---|---|---|
| `presets()` | `/Presets` | `Presets` | new | live |
| `preset(selection)` | `/Preset` | `PresetResult` | new | mock |

## §7 Browsing, searching and artwork

| Rust operation | Route | Response | vs 1.1.3 | Check |
|---|---|---|---|---|
| `browse(key)` | `/Browse` | `Browse` | baseline | live |
| `browse_with_context(key)` | `/Browse` | `Browse` | new | mock |
| `search(key, query)` | `/Browse` | `Browse` | new | mock |
| `artwork(uri)` | `/Artwork` | `Vec<u8>` | new | mock |

## §8 Player groups

| Rust operation | Route | Response | vs 1.1.3 | Check |
|---|---|---|---|---|
| `remove_player(player)` | `/RemoveSlave` | `SyncStatus` | new | mock |
| `add_player(player, name)` | `/AddSlave` | `GroupAdded` | new | mock |
| `add_players(players)` | `/AddSlave` | `GroupAdded` | new | mock |
| `remove_players(players)` | `/RemoveSlave` | `SyncStatus` | new | mock |

## §9 Reboot

| Rust operation | Route | Response | vs 1.1.3 | Check |
|---|---|---|---|---|
| `reboot()` | `POST admin /reboot` | `String` | new | mock |

## §10 Doorbell

| Rust operation | Route | Response | vs 1.1.3 | Check |
|---|---|---|---|---|
| `doorbell()` | `/Doorbell?play=1` | `Doorbell` | new | mock |

## §11 Inputs

| Rust operation | Route | Response | vs 1.1.3 | Check |
|---|---|---|---|---|
| `inputs()` | `/RadioBrowse?service=Capture` | `Radio` | new | live |
| `play_input(url)` | `/Play` | `Playback` | new | mock |
| `input_settings()` | `/Settings?id=capture&schemaVersion=32` | `Settings` | new | live |
| `legacy_input(input_type, index)` | `/Play` | `Playback` | baseline | mock |
| `input_index(index)` | `/Play` | `Playback` | new | mock |
| `select_input(input, index)` | `/Play` | `Playback` | new | mock |

## §12 Bluetooth

| Rust operation | Route | Response | vs 1.1.3 | Check |
|---|---|---|---|---|
| `bluetooth_mode(mode)` | `/audiomodes` | `Update<AudioModes>` | new | mock |

## Controller

| Rust operation | Route | Response | vs 1.1.3 | Check |
|---|---|---|---|---|
| `schedule_alarm(alarm)` | `/Alarms` | `Update<Alarms>` | new | mock |
| `create_playlist(name, params)` | `/AddToPlaylist` | `Reply` | new | mock |
| `play_track(id)` | `/Play` | `Playback` | new | mock |
| `move_playback(to)` | `/MovePlayback` | `Reply` | new | mock |
| `external_source(id)` | `/ExternalSource` | `Reply` | new | mock |
| `set_master()` | `/SetMaster` | `Reply` | new | mock |
| `slave_volume(player)` | `/SlaveVolume` | `SlaveVolume` | new | mock |
| `adjust_slave_volume(player, db)` | `/SlaveVolume` | `Update<SlaveVolume>` | new | mock |
| `unpaired_players()` | `/GetUnpairedSlaves` | `UnpairedPlayers` | new | mock |
| `pair_player(player, channel)` | `/AddSlave` | `Update<GroupAdded>` | new | mock |
| `fixed_group(players, options)` | `/AddSlave` | `Update<GroupAdded>` | new | mock |
| `test_sound(sound, volume, options)` | `/PlayTestSound` | `Reply` | new | mock |
| `cycle_sleep()` | `/Sleep` | `SleepTimer` | new | mock |
| `alarms()` | `/Alarms` | `Alarms` | new | live |
| `save_alarm(params)` | `/Alarms` | `Update<Alarms>` | new | mock |
| `enable_alarm(id, enabled)` | `/Alarms` | `Update<Alarms>` | new | mock |
| `delete_alarm(id)` | `/Alarms` | `Update<Alarms>` | new | mock |
| `set_preset(id, name, encoded_url, options)` | `/SetPreset` | `Update<Presets>` | new | mock |
| `delete_preset(id)` | `/SetPreset` | `Update<Presets>` | new | mock |
| `add(params)` | `/Add` | `Reply` | new | mock |
| `playlist_options(params)` | `/AddToPlaylistOptions` | `PlaylistOptions` | new | live |
| `add_to_playlist(params)` | `/AddToPlaylist` | `Reply` | new | mock |
| `playlists(params)` | `/Playlists` | `Playlists` | new | live |
| `radio_browse(params)` | `/RadioBrowse` | `Radio` | new | live |
| `add_radio_preset(params)` | `/RadioAddPreset` | `Reply` | new | mock |
| `services()` | `/Services` | `Services` | new | live |
| `info(params)` | `/Info` | `MediaInfo` | new | mock |
| `artists(params)` | `/Artists` | `Artists` | new | live |
| `albums(params)` | `/Albums` | `Albums` | new | live |
| `songs(params)` | `/Songs` | `Songs` | new | live |
| `reindex()` | `/Reindex` | `Reply` | baseline | mock |
| `shares()` | `admin /Shares` | `Shares` | new | live |
| `add_share(name, username, password)` | `POST admin /AddShare` | `Update<Shares>` | new | mock |
| `remove_share(name)` | `POST admin /RemoveShare` | `Update<Shares>` | new | mock |
| `settings()` | `/Settings` | `Settings` | new | live |
| `settings_menu(id, schema)` | `/Settings` | `Settings` | new | live |
| `rename(name)` | `/Name` | `Reply` | new | mock |
| `bluetooth_devices()` | `/BTDevices` | `BluetoothDevices` | new | mock |
| `connect_bluetooth(id)` | `/BTDevices` | `Update<BluetoothDevices>` | new | mock |
| `disconnect_bluetooth()` | `/BTDevices?disconnect=1` | `Update<BluetoothDevices>` | new | mock |
| `unpair_bluetooth(id)` | `/BTDevices` | `Update<BluetoothDevices>` | new | mock |
| `git_version()` | `/GitVersion` | `Version` | new | live |
| `initialize()` | `/SetInitialized` | `Reply` | new | mock |
| `upgrade(command)` | `/upgrade` | `Update<UpgradeStatus>` | new | mock |
| `ui_configuration()` | `/ui/Configuration` | `UiConfiguration` | new | live |
| `ui_action(params)` | `/ui/action` | `Reply` | new | mock |

## Player

| Rust operation | Route | Response | vs 1.1.3 | Check |
|---|---|---|---|---|
| `add_favourite(params)` | `/AddFavourite` | `Reply` | new | mock |
| `delete_favourite(params)` | `/DeleteFavourite` | `Reply` | new | mock |
| `genres(params)` | `/Genres` | `Genres` | new | live |
| `composers(params)` | `library /library/v1/Composers` | `Composers` | new | live |
| `folders(params)` | `library /library/v1/Folders` | `Folders` | new | live |
| `library_playlists(params)` | `library /library/v1/Playlists` | `Playlists` | new | live |
| `library_search(params)` | `library /library/v1/Search` | `LibrarySearch` | new | live |
| `library_artwork(params)` | `library /library/v1/Artwork` | `Vec<u8>` | new | mock |
| `expanded_settings()` | `/Settings?expand=1` | `Settings` | new | live |
| `audio_modes()` | `/audiomodes` | `Update<AudioModes>` | new | probe |
| `set_audio_mode(key, value)` | `/audiomodes` | `Update<AudioModes>` | new | mock |
| `set_setting(uri, params)` | `POST setting URI` | `Reply` | new | mock |
| `version()` | `/Version` | `Version` | new | live |
| `ir_codes()` | `/ShowIRCodes` | `IrCode` | new | live |
| `last_scan_code()` | `/LastScanCode` | `IrCode` | new | live |
| `diagnostics()` | `admin /diagnostics` | `String` | new | live |
| `diagnostic_report()` | `admin /diag?print=1` | `String` | new | probe |
| `support_page()` | `admin /diag` | `String` | new | probe |
| `web_home(playnum)` | `admin /ui/Home` | `String` | new | live |
| `home()` | `/ui/Home` | `Screen` | new | live |
| `recently_played()` | `/ui/RecentlyPlayed` | `Screen` | new | live |
| `favourites()` | `/ui/Favourites` | `Screen` | new | live |
| `sources()` | `/ui/Sources` | `Screen` | new | live |
| `ui_search()` | `/ui/Search` | `Screen` | new | live |
| `news()` | `/ui/News` | `Screen` | new | live |
| `ui_presets()` | `/ui/presets` | `Screen` | new | live |
| `ui_queue(start, end)` | `/ui/Queue` | `UiQueue` | new | live |
| `now_playing_menu()` | `/ui/nowPlayingCM` | `ContextMenu` | new | live |
| `queue_item_menu(id)` | `/ui/queueItemCM` | `ContextMenu` | new | live |
| `resolve_sovi_url(params)` | `/ui/resolveSoviURL` | `Reply` | new | mock |

## BluShell

| Rust operation | Route | Response | vs 1.1.3 | Check |
|---|---|---|---|---|
| `radio_search(params)` | `/RadioSearch` | `Radio` | new | mock |
| `radio_presets()` | `/RadioPresets` | `Radio` | new | mock |
| `delete_radio_preset(params)` | `/RadioDeletePreset` | `Reply` | new | mock |

## Discovery (§1 and §13)

| Capability | API | vs 1.1.3 | Check |
|---|---|---|---|
| mDNS primary and secondary players | `Discovery::discover` with `mdns` | primary only | live primary, secondary unverified |
| LSDP player, secondary, pair and hub queries | `Discovery::discover` with `lsdp` | new | live primary, periodic announcement |
| Add/remove events and deduplication | `discover::Event` keyed by address and port | new | additions live, removal offline |
| First device and timeout | `Discovery::first`, `Discovery::discover_one` | partial | offline |
| UDP packet codec | `lsdp::encode`, `lsdp::decode` | new | binary fixtures |

The standalone `lsdp` 3.0 crate provides the codec and UDP listener. BluOS re-exports it as `bluos_api_rs::lsdp`. The `discover` feature enables its Tokio transport. LSDP uses UDP 11430 and seven jittered startup queries. The codec supports both query types, announcements, TXT records, deletes, unknown messages, classes 1–8 and the wildcard. The client listens for announcements. Applications hosting their own services must schedule advertisements and query responses themselves. Dropping the receiver stops discovery. The first-device helper waits up to 75 seconds by default to cover a full announcement period. Set `Discovery::timeout` to change this.

## Request and response details

Of 130 operations, 106 return domain models, 17 return `Reply` for variable or unconfirmed responses, five return text and two return bytes. When migrating from 2.0.0, use `.raw` to access the original XML on models that previously returned `Element`. On memory-limited devices, request small pages because the typed fields and XML tree are both held in memory.

```rust
use bluos_api_rs::{protocol, Album, Response, Result};

fn albums_from_response(response: Response) -> Result<Vec<Album>> {
    let page = protocol::albums(&[]).decode(response)?;
    Ok(page.entries)
}
```

- Use `poll_status` or `poll_sync_status` with the previous `etag`. Suggested timeouts are 100 and 180 seconds. Leave at least a second between long polls of a resource, or 30 seconds for ordinary polling. These are one-shot calls and the caller controls scheduling. Track elapsed playback time locally between changes.
- Use `Status::streaming_actions` for player-advertised skip, back, love and ban operations. An action with no URL is unavailable. `Element::advertised("url")` builds its request. Use a returned response message or the advertised notification. For group members use SyncStatus to get individual volume.
- Browse keys, search keys, parent keys and next keys go into `browse` or `search`. Inspect categories and inline context menus. Use `action` for advertised playURL, autoplayURL and actionURL values, including add-now, add-next, add-last, addAll, shuffle, playRadio, favourite and delete. Never auto-execute entries while browsing.
- Use `ServiceRequest::bind` on a template in `Service.requests` or `Element::bind` on its XML to resolve fixed and item-sourced parameters. Supply extra service-specific filters with `params`. Use `ui_route` on UI configuration entries. Settings expose group IDs, values and URLs through `settings()` and the original tree.
- Queue pages use inclusive zero-based positions. Use summary or bounded pages on memory-limited devices. Legacy input indexes are one-based and exclude Bluetooth. Use `select_input` on firmware 4.2+ or `play_input` for Capture and HUB URLs. Bluetooth modes are manual, automatic, guest and disabled.
- Alarm schedules accept a Sunday-first day mask, timezone, start, optional end or duration, fade and volume. Use additional parameters for image, service, URL, shuffle and backup. Preset options include volume, image, shuffle and canShuffle. Fixed-group options include group, channelMode, slaveChannelMode, distance and slaveDistance. Test sounds accept type and channel.
- Library filters vary by endpoint and service. Try start/end, artist, album, composer, genre or path as advertised. Artists and albums returned empty roots without filters on the test player, then returned entries with an artist. The library playlist route returned data when the top-level Playlists collection was empty.
- The local clients follow same-host GET redirects on configured ports. Web home and diagnostics return HTML. Diagnostic reports may include private logs. Keep report contents and share credentials out of logs. Use trusted local networks for the player's unencrypted HTTP protocol.

## Remaining gaps and device differences

- On the C388 the IR queries returned `na`, the audio modes query returned an empty body, and alarms had no entries. These are valid empty results. BTDevices returned 503, GetUnpairedSlaves returned 400 and both RadioPresets and RadioSearch returned 404. Actual IR reception, Bluetooth pairing, alarm schedules, multiple zones and fixed groups need compatible hardware or configuration for live verification.
- No live mutation tests are part of the suite. Controller-specific writes, legacy commands, firmware upgrades and third-party service behavior need independent confirmation. Only invoke advertised settings with the appropriate method. Settings pages for Wi-Fi, share configuration and playlist uploads have no dedicated provisioning workflow.
- Service-specific account login, remote cloud APIs, arbitrary external artwork hosts, rendering the Controller UI and sending support requests are outside the local player client. Use the artwork URL separately for external HTTPS images. XML and binary responses are buffered. The blocking client limits bodies to 64 MiB.
- The controller and firmware can supply new routes dynamically. No exhaustive firmware endpoint index was found. Use `Request::get`, `form` and `execute` for additional same-player operations. Generic XML responses retain unmodeled fields.

## Running checks

Run `cargo test --all-features` for the offline fixtures and local HTTP server. To opt into live checks, set `BLUOS_HOST` to a player IP and run `cargo test --all-features --test live -- --ignored`. The live suite queries player state and discovers devices without issuing controls.
