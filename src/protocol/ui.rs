macro_rules! ui_operations {
    ($emit:ident) => {
        $emit! {
            fn ui_configuration() -> UiConfiguration {
                Request::get("/ui/Configuration")
            }

            fn home() -> Screen {
                Request::get("/ui/Home")
            }

            fn recently_played() -> Screen {
                Request::get("/ui/RecentlyPlayed")
            }

            fn favourites() -> Screen {
                Request::get("/ui/Favourites")
            }

            fn sources() -> Screen {
                Request::get("/ui/Sources")
            }

            fn ui_search() -> Screen {
                Request::get("/ui/Search")
            }

            fn news() -> Screen {
                Request::get("/ui/News")
            }

            fn ui_presets() -> Screen {
                Request::get("/ui/presets")
            }

            fn ui_queue(start: u64, end: u64) -> UiQueue {
                Request::get("/ui/Queue")
                    .param("start", start)
                    .param("end", end)
                    .check(start <= end, "page")
            }

            fn now_playing_menu() -> ContextMenu {
                Request::get("/ui/nowPlayingCM")
            }

            fn queue_item_menu(id: u64) -> ContextMenu {
                Request::get("/ui/queueItemCM").param("id", id)
            }

            fn resolve_sovi_url(params: Params<'_>) -> Reply {
                Request::get("/ui/resolveSoviURL").params(params)
            }

            fn ui_action(params: Params<'_>) -> Reply {
                Request::get("/ui/action").params(params)
            }
        }
    };
}
