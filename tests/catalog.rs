#[cfg(feature = "blocking")]
use bluos_api_rs::BlockingBluOS;
#[cfg(feature = "async")]
use bluos_api_rs::BluOS;
use bluos_api_rs::protocol::*;
#[cfg(any(feature = "async", feature = "blocking"))]
use bluos_api_rs::{Encoded, Player};
use std::net::SocketAddr;
#[cfg(any(feature = "async", feature = "blocking"))]
mod mock {
    use super::*;
    use std::{
        io::{BufRead, BufReader, Read, Write},
        net::TcpListener,
        thread,
        time::Duration,
    };
    pub fn server(expected: Vec<(Encoded, &'static str)>) -> (Player, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let player = Player {
            port,
            admin_port: port,
            settings_port: port,
            library_port: port,
            ..Player::new("127.0.0.1")
        };
        let handle = thread::spawn(move || {
            for (r, reply) in expected {
                let (mut stream, _) = listener.accept().unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(3)))
                    .unwrap();
                let mut reader = BufReader::new(&mut stream);
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                let method = match r.method {
                    Method::Get => "GET",
                    Method::Post => "POST",
                };
                assert_eq!(line, format!("{method} {} HTTP/1.1\r\n", r.path));
                loop {
                    line.clear();
                    assert_ne!(reader.read_line(&mut line).unwrap(), 0);
                    if line == "\r\n" {
                        break;
                    }
                }
                let mut body = vec![0; r.body.len()];
                reader.read_exact(&mut body).unwrap();
                assert_eq!(body, r.body);
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{}",
                    reply.len(),
                    reply
                )
                .unwrap();
            }
        });
        (player, handle)
    }
}
#[test]
fn operation_catalog() {
    let peer: SocketAddr = "192.0.2.1:11000".parse().unwrap();
    let peer2: SocketAddr = "192.0.2.2:11010".parse().unwrap();
    let alarm = AlarmSchedule {
        id: None,
        hour: 7,
        minute: 30,
        days: [true; 7],
        duration: Some(30),
        end: None,
        volume: 25,
        fade_in: true,
        enabled: true,
        source: "test",
        timezone: "UTC",
    };
    let mut expected = vec![];
    macro_rules! case {
        ($req:expr,$method:ident,$target:ident,$path:literal,$reply:literal) => {{
            let req = $req;
            let wire = req.encode().unwrap();
            assert_eq!(wire.method, Method::$method);
            assert_eq!(wire.target, Target::$target);
            assert_eq!(wire.path.split('?').next(), Some($path));
            req.decode(Response::ok($reply)).unwrap();
            expected.push((wire, $reply));
        }};
    }
    include!("cases.inc");
    #[cfg(feature = "blocking")]
    {
        let (player, handle) = mock::server(expected.clone());
        let client = BlockingBluOS::from_player(player).unwrap();
        macro_rules! case {
            ($req:expr,$($rest:tt)*) => {
                client.execute($req).unwrap()
            };
        }
        include!("cases.inc");
        handle.join().unwrap();
    }
    #[cfg(feature = "async")]
    {
        let (player, handle) = mock::server(expected);
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async {
                let client = BluOS::from_player(player).unwrap();
                macro_rules! case {
                    ($req:expr,$($rest:tt)*) => {
                        client.execute($req).await.unwrap()
                    };
                }
                include!("cases.inc");
            });
        handle.join().unwrap();
    }
}
