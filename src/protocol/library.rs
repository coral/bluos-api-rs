macro_rules! library_operations {
    ($emit:ident) => {
        $emit! {
            fn create_playlist(name: &str, params: Params<'_>) -> Reply {
                add_to_playlist(params)
                    .param("create", 1)
                    .param("name", name)
            }

            fn add(params: Params<'_>) -> Reply {
                Request::get("/Add").params(params)
            }

            fn playlist_options(params: Params<'_>) -> PlaylistOptions {
                Request::get("/AddToPlaylistOptions").params(params)
            }

            fn add_to_playlist(params: Params<'_>) -> Reply {
                Request::get("/AddToPlaylist").params(params)
            }

            fn playlists(params: Params<'_>) -> Playlists {
                Request::get("/Playlists").params(params)
            }

            fn add_favourite(params: Params<'_>) -> Reply {
                Request::get("/AddFavourite").params(params)
            }

            fn delete_favourite(params: Params<'_>) -> Reply {
                Request::get("/DeleteFavourite").params(params)
            }

            fn radio_browse(params: Params<'_>) -> Radio {
                Request::get("/RadioBrowse").params(params)
            }

            fn radio_search(params: Params<'_>) -> Radio {
                Request::get("/RadioSearch").params(params)
            }

            fn radio_presets() -> Radio {
                Request::get("/RadioPresets")
            }

            fn add_radio_preset(params: Params<'_>) -> Reply {
                Request::get("/RadioAddPreset").params(params)
            }

            fn delete_radio_preset(params: Params<'_>) -> Reply {
                Request::get("/RadioDeletePreset").params(params)
            }

            fn services() -> Services {
                Request::get("/Services")
            }

            fn info(params: Params<'_>) -> MediaInfo {
                Request::get("/Info").params(params)
            }

            fn artists(params: Params<'_>) -> Artists {
                Request::get("/Artists").params(params)
            }

            fn albums(params: Params<'_>) -> Albums {
                Request::get("/Albums").params(params)
            }

            fn songs(params: Params<'_>) -> Songs {
                Request::get("/Songs").params(params)
            }

            fn genres(params: Params<'_>) -> Genres {
                Request::get("/Genres").params(params)
            }

            fn composers(params: Params<'_>) -> Composers {
                Request::get("/library/v1/Composers")
                    .target(Target::Library)
                    .params(params)
            }

            fn folders(params: Params<'_>) -> Folders {
                Request::get("/library/v1/Folders")
                    .target(Target::Library)
                    .params(params)
            }

            fn library_playlists(params: Params<'_>) -> Playlists {
                Request::get("/library/v1/Playlists")
                    .target(Target::Library)
                    .params(params)
            }

            fn library_search(params: Params<'_>) -> LibrarySearch {
                Request::get("/library/v1/Search")
                    .target(Target::Library)
                    .params(params)
            }

            fn library_artwork(params: Params<'_>) -> Vec<u8> {
                Request::get("/library/v1/Artwork")
                    .target(Target::Library)
                    .params(params)
            }

            fn reindex() -> Reply {
                Request::get("/Reindex")
            }

            fn shares() -> Shares {
                Request::get("/Shares").target(Target::Admin)
            }

            fn add_share(name: &str, username: &str, password: &str) -> Update<Shares> {
                Request::get("/AddShare").target(Target::Admin).form(&[
                    ("sharename", name),
                    ("username", username),
                    ("password", password),
                ])
            }

            fn remove_share(name: &str) -> Update<Shares> {
                Request::get("/RemoveShare")
                    .target(Target::Admin)
                    .form(&[("sharename", name)])
            }
        }
    };
}
