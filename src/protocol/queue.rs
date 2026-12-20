macro_rules! queue_operations {
    ($emit:ident) => {
        $emit! {
            fn queue() -> Playlist {
                Request::get("/Playlist")
            }

            fn queue_summary() -> Playlist {
                Request::get("/Playlist?length=1")
            }

            fn queue_page(start: u64, end: u64) -> Playlist {
                Request::get("/Playlist")
                    .param("start", start)
                    .param("end", end)
                    .check(start <= end, "page")
            }

            fn delete_track(id: u64) -> Deleted {
                Request::get("/Delete").param("id", id)
            }

            fn move_track(old: u64, new: u64) -> Moved {
                Request::get("/Move").param("new", new).param("old", old)
            }

            fn clear_queue() -> Playlist {
                Request::get("/Clear")
            }

            fn save_queue(name: &str) -> Saved {
                Request::get("/Save").param("name", name)
            }
        }
    };
}
