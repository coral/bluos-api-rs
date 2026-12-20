macro_rules! system_operations {
    ($emit:ident) => {
        $emit! {
            fn reboot() -> String {
                Request::get("/reboot")
                    .target(Target::Admin)
                    .form(&[("yes", "1")])
            }

            fn doorbell() -> Doorbell {
                Request::get("/Doorbell?play=1")
            }

            fn version() -> Version {
                Request::get("/Version")
            }

            fn git_version() -> Version {
                Request::get("/GitVersion")
            }

            fn ir_codes() -> IrCode {
                Request::get("/ShowIRCodes")
            }

            fn last_scan_code() -> IrCode {
                Request::get("/LastScanCode")
            }

            fn diagnostics() -> String {
                Request::get("/diagnostics").target(Target::Admin)
            }

            fn diagnostic_report() -> String {
                Request::get("/diag?print=1").target(Target::Admin)
            }

            fn support_page() -> String {
                Request::get("/diag").target(Target::Admin)
            }

            fn web_home(playnum: u32) -> String {
                Request::get("/ui/Home")
                    .target(Target::Admin)
                    .param("playnum", playnum)
            }

            fn initialize() -> Reply {
                Request::get("/SetInitialized")
            }

            fn upgrade(command: &str) -> Update<UpgradeStatus> {
                Request::get("/upgrade").param("upgrade", command)
            }
        }
    };
}
