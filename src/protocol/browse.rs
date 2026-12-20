macro_rules! browse_operations {
    ($emit:ident) => {
        $emit! {
            fn browse(key: Option<&str>) -> Browse {
                Request::get("/Browse").optional("key", key)
            }

            fn browse_with_context(key: &str) -> Browse {
                Request::get("/Browse")
                    .param("key", key)
                    .param("withContextMenuItems", 1)
            }

            fn search(key: Option<&str>, query: &str) -> Browse {
                Request::get("/Browse")
                    .optional("key", key)
                    .param("q", query)
            }

            fn artwork(uri: &str) -> Vec<u8> {
                Request::get(uri).optional(
                    "followRedirects",
                    (uri.starts_with("/Artwork") && !uri.contains("followRedirects=")).then_some(1),
                )
            }
        }
    };
}
