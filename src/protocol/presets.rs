macro_rules! presets_operations {
    ($emit:ident) => {
        $emit! {
            fn presets() -> Presets {
                Request::get("/Presets")
            }

            fn preset(selection: PresetSelection) -> PresetResult {
                Request::get("/Preset").param(
                    "id",
                    match selection {
                        PresetSelection::Next => "+1".into(),
                        PresetSelection::Previous => "-1".into(),
                        PresetSelection::Id(id) => id.to_string(),
                    },
                )
            }

            fn set_preset(id: u32, name: &str, encoded_url: &str, options: Params<'_>) -> Update<Presets> {
                Request::get("/SetPreset")
                    .param("id", id)
                    .param("name", name)
                    .param("encoded_url", encoded_url)
                    .params(options)
            }

            fn delete_preset(id: u32) -> Update<Presets> {
                Request::get("/SetPreset")
                    .param("delete", 1)
                    .param("id", id)
            }
        }
    };
}
