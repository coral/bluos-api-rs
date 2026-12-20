macro_rules! alarms_operations {
    ($emit:ident) => {
        $emit! {
            fn schedule_alarm(alarm: &AlarmSchedule<'_>) -> Reply {
                alarm.request()
            }

            fn cycle_sleep() -> Element {
                Request::get("/Sleep")
            }

            fn alarms() -> Alarms {
                Request::get("/Alarms")
            }

            fn save_alarm(params: Params<'_>) -> Reply {
                Request::get("/Alarms").params(params)
            }

            fn enable_alarm(id: u32, enabled: bool) -> Reply {
                Request::get("/Alarms")
                    .param("id", id)
                    .param("enable", u8::from(enabled))
            }

            fn delete_alarm(id: u32) -> Reply {
                Request::get("/Alarms").param("id", id).param("delete", 1)
            }
        }
    };
}
