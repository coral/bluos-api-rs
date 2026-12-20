macro_rules! groups_operations {
    ($emit:ident) => {
        $emit! {
            fn remove_player(player: SocketAddr) -> SyncStatus {
                group("/RemoveSlave", &[player])
            }

            fn add_player(player: SocketAddr, name: Option<&str>) -> GroupAdded {
                group("/AddSlave", &[player]).optional("group", name)
            }

            fn add_players(players: &[SocketAddr]) -> GroupAdded {
                group("/AddSlave", players)
            }

            fn remove_players(players: &[SocketAddr]) -> SyncStatus {
                group("/RemoveSlave", players)
            }
        }
    };
}
