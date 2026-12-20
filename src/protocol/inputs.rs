macro_rules! inputs_operations {
    ($emit:ident) => {
        $emit! {
            fn inputs() -> Radio {
                Request::get("/RadioBrowse?service=Capture")
            }

            fn play_input(url: &str) -> Playback {
                Request::get("/Play").param("url", capture_url(url))
            }

            fn input_settings() -> Settings {
                Request::get("/Settings?id=capture&schemaVersion=32")
            }

            fn legacy_input(input_type: &str, index: u32) -> Playback {
                Request::get("/Play")
                    .param("inputType", input_type)
                    .param("index", index)
                    .check(index > 0, "input index")
            }

            fn input_index(index: u32) -> Playback {
                Request::get("/Play")
                    .param("inputIndex", index)
                    .check(index > 0, "input index")
            }

            fn select_input(input: Input, index: u32) -> Playback {
                Request::get("/Play")
                    .param(
                        "inputTypeIndex",
                        format!("{input:?}-{index}").to_ascii_lowercase(),
                    )
                    .check(index > 0, "input index")
            }

            fn bluetooth_mode(mode: BluetoothMode) -> Update<AudioModes> {
                Request::get("/audiomodes").param("bluetoothAutoplay", mode as u8)
            }
        }
    };
}
