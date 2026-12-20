macro_rules! playback_operations {
    ($emit:ident) => {
        $emit! {
            fn status() -> Status {
                Request::get("/Status")
            }

            fn poll_status(etag: &str, seconds: u32) -> Status {
                Request::get("/Status")
                    .poll(etag, seconds)
                    .check(seconds >= 10, "status timeout")
            }

            fn sync_status() -> SyncStatus {
                Request::get("/SyncStatus")
            }

            fn poll_sync_status(etag: &str, seconds: u32) -> SyncStatus {
                Request::get("/SyncStatus").poll(etag, seconds)
            }
        }
    };
}
