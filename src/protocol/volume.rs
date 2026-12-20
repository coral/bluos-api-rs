macro_rules! volume_operations {
    ($emit:ident) => {
        $emit! {
            fn set_group_volume(level: u8, all: bool) -> Volume {
                set_volume(level).group_volume(all)
            }

            fn mute_group(muted: bool, all: bool) -> Volume {
                mute(muted).group_volume(all)
            }

            fn adjust_group_db(db: f64, all: bool) -> Volume {
                adjust_db(db).group_volume(all)
            }

            fn set_group_db(db: f64, all: bool) -> Volume {
                set_db(db).group_volume(all)
            }

            fn volume() -> Volume {
                Request::get("/Volume")
            }

            fn poll_volume(etag: &str, seconds: u32) -> Volume {
                Request::get("/Volume").poll(etag, seconds)
            }

            fn set_volume(level: u8) -> Volume {
                Request::get("/Volume")
                    .param("level", level)
                    .check(level <= 100, "volume")
            }

            fn set_db(db: f64) -> Volume {
                Request::get("/Volume")
                    .param("abs_db", db)
                    .check(db.is_finite(), "db")
            }

            fn adjust_db(delta: f64) -> Volume {
                Request::get("/Volume")
                    .param("db", delta)
                    .check(delta.is_finite(), "db")
            }

            fn mute(muted: bool) -> Volume {
                Request::get("/Volume").param("mute", u8::from(muted))
            }
        }
    };
}
