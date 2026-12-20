macro_rules! transport_operations {
    ($emit:ident) => {
        $emit! {
            fn play() -> Playback {
                Request::get("/Play")
            }

            fn play_track(id: u64) -> Playback {
                Request::get("/Play").param("id", id)
            }

            fn seek(seconds: u64, id: Option<u64>) -> Playback {
                Request::get("/Play")
                    .param("seek", seconds)
                    .optional("id", id)
            }

            fn play_url(url: &str) -> Playback {
                Request::get("/Play").param("url", url)
            }

            fn pause() -> Playback {
                Request::get("/Pause")
            }

            fn toggle_pause() -> Playback {
                Request::get("/Pause?toggle=1")
            }

            fn stop() -> Playback {
                Request::get("/Stop")
            }

            fn skip() -> TrackId {
                Request::get("/Skip")
            }

            fn back() -> TrackId {
                Request::get("/Back")
            }

            fn shuffle(enabled: bool) -> Playlist {
                Request::get("/Shuffle").param("state", u8::from(enabled))
            }

            fn repeat(mode: Repeat) -> Playlist {
                Request::get("/Repeat").param("state", mode as u8)
            }

            fn action(uri: &str) -> ActionResult {
                Request::get(uri)
            }
        }
    };
}
