macro_rules! devices_operations {
    ($emit:ident) => {
        $emit! {
            fn move_playback(to: SocketAddr) -> Reply {
                Request::get("/MovePlayback")
                    .param("id", to.ip())
                    .param("port", to.port())
            }

            fn external_source(id: &str) -> Reply {
                Request::get("/ExternalSource").param("id", id)
            }

            fn set_master() -> Reply {
                Request::get("/SetMaster")
            }

            fn slave_volume(player: SocketAddr) -> SlaveVolume {
                group("/SlaveVolume", &[player])
            }

            fn adjust_slave_volume(player: SocketAddr, db: f64) -> Update<SlaveVolume> {
                group("/SlaveVolume", &[player])
                    .param("db", db)
                    .check(db.is_finite(), "db")
            }

            fn unpaired_players() -> UnpairedPlayers {
                Request::get("/GetUnpairedSlaves")
            }

            fn pair_player(player: SocketAddr, channel: &str) -> Update<GroupAdded> {
                group("/AddSlave", &[player])
                    .param("pairSlave", 1)
                    .param("slaveChannelMode", channel)
            }

            fn fixed_group(players: &[SocketAddr], options: Params<'_>) -> Update<GroupAdded> {
                group("/AddSlave", players).params(options)
            }

            fn test_sound(sound: &str, volume: u8, options: Params<'_>) -> Reply {
                Request::get("/PlayTestSound")
                    .param("sound", sound)
                    .param("volume", volume)
                    .check(volume <= 100, "volume")
                    .params(options)
            }
        }
    };
}
