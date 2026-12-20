macro_rules! settings_operations {
    ($emit:ident) => {
        $emit! {
            fn settings() -> Settings {
                Request::get("/Settings")
            }

            fn expanded_settings() -> Settings {
                Request::get("/Settings?expand=1")
            }

            fn settings_menu(id: &str, schema: u32) -> Settings {
                Request::get("/Settings")
                    .param("id", id)
                    .param("schemaVersion", schema)
            }

            fn audio_modes() -> Update<AudioModes> {
                Request::get("/audiomodes")
            }

            fn set_audio_mode(key: &str, value: &str) -> Update<AudioModes> {
                Request::get("/audiomodes").param(key, value)
            }

            fn set_setting(uri: &str, params: Params<'_>) -> Reply {
                Request::get(uri).form(params)
            }

            fn rename(name: &str) -> Reply {
                Request::get("/Name").param("set", name)
            }

            fn bluetooth_devices() -> BluetoothDevices {
                Request::get("/BTDevices")
            }

            fn connect_bluetooth(id: &str) -> Update<BluetoothDevices> {
                Request::get("/BTDevices").param("connect", id)
            }

            fn disconnect_bluetooth() -> Update<BluetoothDevices> {
                Request::get("/BTDevices?disconnect=1")
            }

            fn unpair_bluetooth(id: &str) -> Update<BluetoothDevices> {
                Request::get("/BTDevices").param("unpair", id)
            }
        }
    };
}
