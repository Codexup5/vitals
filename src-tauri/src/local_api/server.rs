//! The socket side of the local API: the listener on `127.0.0.1`, a thread per client, at most eight at once. HTTP/1.1
//! is written by hand over `std::net`, the way `sensors::lhm` speaks it to `LibreHardwareMonitor`: three `GET` routes,
//! every answer closes the connection.

use std::io::{self, Read as _, Write as _};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use vitals_ipc::local_api::PORT;
use vitals_ipc::{ApiHealth, ApiSnapshot, ApiStatus, Volume};

use super::{MAX_HEAD, Refusal, Route, json_answer, refusal_answer, route, sse_frame, sse_head};
use vitals_core::sensors::{LIVE_STEP, LiveSensors};

/// The clients served at once: a ninth gets `503`
const MAX_CLIENTS: usize = 8;
/// The whole request head comes within this, and a write waits no longer
const TIMEOUT: Duration = Duration::from_secs(5);
/// A failed accept (out of handles, say) is not retried in a spin
const ACCEPT_RETRY: Duration = Duration::from_millis(100);

/// What the answers are made of. Function pointers rather than the modules themselves keep this side testable
/// without a Windows PC under it.
#[derive(Debug)]
pub struct Sources {
    pub sensors: Arc<LiveSensors>,
    /// Asks for the live sampler: it runs while somebody asks, and the first ask starts it
    pub start_sampler: fn(&Arc<LiveSensors>),
    pub volumes: fn() -> Vec<Volume>,
    pub version: &'static str,
}

/// One of the clients being served; the place it takes is given back when it is dropped.
struct Client {
    count: Arc<AtomicUsize>,
}

impl Client {
    /// Takes a place, or `None` when the clients at once are at the limit.
    fn admit(count: &Arc<AtomicUsize>) -> Option<Self> {
        if count.fetch_add(1, Ordering::SeqCst) >= MAX_CLIENTS {
            count.fetch_sub(1, Ordering::SeqCst);
            return None;
        }
        Some(Self {
            count: Arc::clone(count),
        })
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        self.count.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Where the blank line that ends the head is, counted past it.
fn head_end(bytes: &[u8]) -> Option<usize> {
    bytes
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .map(|at| at + 4)
}

/// Whether the bytes hold a whole head that is not longer than the limit.
fn is_complete(bytes: &[u8]) -> bool {
    head_end(bytes).is_some_and(|end| end <= MAX_HEAD)
}

/// Reads until the blank line, the limit or the end of the time: a client that trickles its bytes is cut off too.
fn read_head(stream: &mut TcpStream) -> io::Result<Vec<u8>> {
    let deadline = Instant::now() + TIMEOUT;
    let mut head = Vec::new();
    let mut chunk = [0_u8; 1024];
    while !is_complete(&head) && head.len() < MAX_HEAD {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        stream.set_read_timeout(Some(left))?;
        let count = stream.read(&mut chunk)?;
        if count == 0 {
            break;
        }
        head.extend_from_slice(chunk.get(..count).unwrap_or_default());
    }
    Ok(head)
}

fn health_answer(sources: &Sources) -> io::Result<Vec<u8>> {
    let health = ApiHealth {
        status: ApiStatus::Ok,
        version: sources.version.to_owned(),
    };
    Ok(json_answer(&serde_json::to_string(&health)?))
}

/// The sensors as the window gets them and the fixed drives. A snapshot is an ask like the window's poll: it keeps
/// the live sampler running and waits for its first reading, so an agent that only polls gets fresh readings.
fn snapshot_answer(sources: &Sources) -> io::Result<Vec<u8>> {
    (sources.start_sampler)(&sources.sensors);
    sources.sensors.wait_reading();
    let snapshot = ApiSnapshot {
        version: sources.version.to_owned(),
        sensors: sources.sensors.snapshot(chrono::Utc::now().timestamp()),
        volumes: (sources.volumes)(),
    };
    Ok(json_answer(&serde_json::to_string(&snapshot)?))
}

/// The live stream: a frame of the sensors every step until a write fails, which is the client gone. The stream is a
/// subscriber for as long as it lives, so the sampler runs for it and stops some time after the last one is gone.
fn stream_live(stream: &mut TcpStream, sources: &Sources) -> io::Result<()> {
    let _subscription = sources.sensors.subscribe();
    (sources.start_sampler)(&sources.sensors);
    sources.sensors.wait_reading();
    stream.write_all(&sse_head())?;
    loop {
        let sensors = sources.sensors.snapshot(chrono::Utc::now().timestamp());
        stream.write_all(sse_frame(&sensors).as_bytes())?;
        stream.flush()?;
        std::thread::sleep(LIVE_STEP);
    }
}

/// Reads a request and answers it.
fn handle(mut stream: TcpStream, port: u16, sources: &Sources) -> io::Result<()> {
    stream.set_write_timeout(Some(TIMEOUT))?;
    let head = read_head(&mut stream)?;
    let answer = if is_complete(&head) {
        match route(&head, port) {
            Ok(Route::Health) => health_answer(sources)?,
            Ok(Route::Snapshot) => snapshot_answer(sources)?,
            Ok(Route::Live) => return stream_live(&mut stream, sources),
            Err(refusal) => refusal_answer(refusal),
        }
    } else {
        refusal_answer(Refusal::BadRequest)
    };
    stream.write_all(&answer)?;
    stream.flush()
}

/// Tells a client over the limit so, on the accepting thread: the answer is a few bytes and fits the socket's buffer.
fn turn_away(mut stream: TcpStream) {
    if stream.set_write_timeout(Some(TIMEOUT)).is_ok() {
        // The client may be gone already: there is nobody to tell
        let _ = stream.write_all(&refusal_answer(Refusal::Busy));
    }
}

/// Accepts the clients of `listener` for ever, a thread each. The `Host` of a request must name the listener's own port.
pub fn serve(listener: &TcpListener, sources: &Arc<Sources>) {
    let port = match listener.local_addr() {
        Ok(address) => address.port(),
        Err(error) => {
            tracing::error!("the local API does not know its port: {error}");
            return;
        }
    };
    let clients = Arc::new(AtomicUsize::new(0));
    for accepted in listener.incoming() {
        let stream = match accepted {
            Ok(stream) => stream,
            Err(error) => {
                tracing::warn!("the local API did not accept a client: {error}");
                std::thread::sleep(ACCEPT_RETRY);
                continue;
            }
        };
        let Some(client) = Client::admit(&clients) else {
            turn_away(stream);
            continue;
        };
        let sources = Arc::clone(sources);
        let spawned = std::thread::Builder::new()
            .name("local-api-client".to_owned())
            .spawn(move || {
                let _client = client;
                if let Err(error) = handle(stream, port, &sources) {
                    tracing::debug!("a local API client was not answered: {error}");
                }
            });
        if let Err(error) = spawned {
            tracing::warn!("the local API client thread did not start: {error}");
        }
    }
}

/// Binds `127.0.0.1` on the port of the contract and serves it on a thread of its own.
///
/// # Errors
///
/// The port is taken or the thread does not spawn; the panel goes on without the API.
pub fn start(sources: Sources) -> io::Result<()> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, PORT))?;
    let sources = Arc::new(sources);
    std::thread::Builder::new()
        .name("local-api".to_owned())
        .spawn(move || serve(&listener, &sources))?;
    tracing::info!("the local API listens on 127.0.0.1:{PORT}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use vitals_ipc::{CpuReading, SensorReading, SensorsLive};

    /// Every socket read of the tests gives up after this, so a server that hangs fails a test rather than stalls it
    const READ_TIMEOUT: Duration = Duration::from_secs(10);
    /// The time of the reading the sources keep: far from now, so that the points of the live span are trimmed away
    const KEPT_TIME: i64 = 1_700_000_000;

    fn no_sampler(_: &Arc<LiveSensors>) {}

    fn one_volume() -> Vec<Volume> {
        vec![Volume {
            letter: "C".to_owned(),
            label: "System".to_owned(),
            total_bytes: 1000,
            free_bytes: 250,
        }]
    }

    fn kept_reading() -> SensorReading {
        SensorReading {
            time: KEPT_TIME,
            cpu: CpuReading {
                name: Some("Test CPU".to_owned()),
                load_pct: Some(12.5),
                mhz: Some(4000.0),
                base_mhz: Some(3600.0),
                temp_c: Some(55.0),
                power_w: Some(65.0),
            },
            ram_used_bytes: Some(16),
            ram_total_bytes: Some(64),
            gpus: Vec::new(),
            fans: Vec::new(),
            has_lhm: true,
        }
    }

    fn sources() -> Arc<Sources> {
        let sensors = Arc::<LiveSensors>::default();
        sensors.keep(kept_reading());
        Arc::new(Sources {
            sensors,
            start_sampler: no_sampler,
            volumes: one_volume,
            version: env!("CARGO_PKG_VERSION"),
        })
    }

    /// Serves `sources` on a free loopback port from a thread of its own, and gives the port.
    fn start_server(sources: &Arc<Sources>) -> u16 {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let sources = Arc::clone(sources);
        std::thread::spawn(move || serve(&listener, &sources));
        port
    }

    fn connect(port: u16) -> TcpStream {
        let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
        stream.set_read_timeout(Some(READ_TIMEOUT)).unwrap();
        stream.set_write_timeout(Some(READ_TIMEOUT)).unwrap();
        stream
    }

    fn request(method: &str, path: &str, host: &str) -> String {
        format!("{method} {path} HTTP/1.1\r\nHost: {host}\r\nAccept: */*\r\n\r\n")
    }

    fn own_host(port: u16) -> String {
        format!("127.0.0.1:{port}")
    }

    /// An answer cut into its status, headers and body.
    struct Reply {
        status: u16,
        headers: Vec<(String, String)>,
        body: String,
    }

    impl Reply {
        fn header(&self, name: &str) -> Option<&str> {
            self.headers
                .iter()
                .find(|(key, _)| key.eq_ignore_ascii_case(name))
                .map(|(_, value)| value.as_str())
        }
    }

    fn parse_head(head: &str) -> (u16, Vec<(String, String)>) {
        let mut lines = head.split("\r\n");
        let status = lines
            .next()
            .and_then(|line| line.split(' ').nth(1))
            .and_then(|code| code.parse().ok())
            .unwrap();
        let headers = lines
            .filter_map(|line| line.split_once(':'))
            .map(|(name, value)| (name.to_owned(), value.trim().to_owned()))
            .collect();
        (status, headers)
    }

    /// Reads an answer to the end of the connection, which every answer but the live stream closes.
    fn read_reply(stream: &mut TcpStream) -> Reply {
        let mut bytes = Vec::new();
        stream.read_to_end(&mut bytes).unwrap();
        let text = String::from_utf8(bytes).unwrap();
        let (head, body) = text.split_once("\r\n\r\n").unwrap();
        let (status, headers) = parse_head(head);
        Reply {
            status,
            headers,
            body: body.to_owned(),
        }
    }

    fn exchange(port: u16, raw: &str) -> Reply {
        let mut stream = connect(port);
        stream.write_all(raw.as_bytes()).unwrap();
        read_reply(&mut stream)
    }

    fn get(port: u16, path: &str) -> Reply {
        exchange(port, &request("GET", path, &own_host(port)))
    }

    /// The head of a live stream and its first frame, read as far as the frame's blank line.
    fn read_first_frame(stream: &mut TcpStream) -> (Reply, String) {
        let mut text = String::new();
        let mut chunk = [0_u8; 4096];
        loop {
            if let Some((head, rest)) = text.split_once("\r\n\r\n")
                && let Some((frame, _)) = rest.split_once("\n\n")
            {
                let (status, headers) = parse_head(head);
                let reply = Reply {
                    status,
                    headers,
                    body: String::new(),
                };
                return (reply, frame.to_owned());
            }
            let count = stream.read(&mut chunk).unwrap();
            assert_ne!(
                count, 0,
                "the stream ended before its first frame: {text:?}"
            );
            text.push_str(std::str::from_utf8(&chunk[..count]).unwrap());
        }
    }

    fn open_live(port: u16) -> (TcpStream, Reply, String) {
        let mut stream = connect(port);
        stream
            .write_all(request("GET", "/api/v1/live", &own_host(port)).as_bytes())
            .unwrap();
        let (reply, frame) = read_first_frame(&mut stream);
        (stream, reply, frame)
    }

    /// The open live streams: each holds a `LiveSubscription`, which holds a handle of the sensors beside the one of
    /// the sources.
    fn subscribers(sources: &Sources) -> usize {
        Arc::strong_count(&sources.sensors) - 1
    }

    /// Waits until the open streams are `count`, up to the read timeout; says how many there were in the end.
    fn wait_subscribers(sources: &Sources, count: usize) -> usize {
        let deadline = Instant::now() + READ_TIMEOUT;
        while subscribers(sources) != count && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
        }
        subscribers(sources)
    }

    #[test]
    fn health_answers_ok_with_the_version() {
        let port = start_server(&sources());
        let reply = get(port, "/api/v1/health");
        assert_eq!(reply.status, 200);
        assert_eq!(reply.header("Content-Type"), Some("application/json"));
        assert_eq!(reply.header("Connection"), Some("close"));
        assert_eq!(reply.header("Cache-Control"), Some("no-store"));
        let health: ApiHealth = serde_json::from_str(&reply.body).unwrap();
        assert_eq!(
            health,
            ApiHealth {
                status: ApiStatus::Ok,
                version: env!("CARGO_PKG_VERSION").to_owned(),
            }
        );
    }

    #[test]
    fn snapshot_holds_the_kept_reading_and_the_volume() {
        let port = start_server(&sources());
        let reply = get(port, "/api/v1/snapshot");
        assert_eq!(reply.status, 200);
        assert_eq!(reply.header("Content-Type"), Some("application/json"));
        let snapshot: ApiSnapshot = serde_json::from_str(&reply.body).unwrap();
        assert_eq!(snapshot.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(
            snapshot.sensors.reading.map(|reading| reading.time),
            Some(KEPT_TIME)
        );
        assert_eq!(snapshot.volumes, one_volume());
    }

    #[test]
    fn live_streams_the_sensors_and_counts_its_client_while_it_is_open() {
        let sources = sources();
        let port = start_server(&sources);
        let (stream, reply, frame) = open_live(port);
        assert_eq!(reply.status, 200);
        assert_eq!(reply.header("Content-Type"), Some("text/event-stream"));
        let (event, data) = frame.split_once('\n').unwrap();
        assert_eq!(event, "event: live");
        let live: SensorsLive = serde_json::from_str(data.strip_prefix("data: ").unwrap()).unwrap();
        assert_eq!(
            live,
            sources.sensors.snapshot(chrono::Utc::now().timestamp())
        );
        assert_eq!(live.reading, Some(kept_reading()));
        assert_eq!(wait_subscribers(&sources, 1), 1);
        drop(stream);
        assert_eq!(wait_subscribers(&sources, 0), 0);
    }

    #[test]
    fn a_post_is_not_allowed() {
        let port = start_server(&sources());
        let reply = exchange(port, &request("POST", "/api/v1/health", &own_host(port)));
        assert_eq!(reply.status, 405);
        assert_eq!(reply.header("Allow"), Some("GET"));
    }

    #[test]
    fn a_foreign_host_is_forbidden() {
        let port = start_server(&sources());
        let reply = exchange(port, &request("GET", "/api/v1/health", "evil.example"));
        assert_eq!(reply.status, 403);
        assert_eq!(reply.body, "");
    }

    #[test]
    fn a_ninth_client_is_turned_away_while_eight_are_live() {
        let sources = sources();
        let port = start_server(&sources);
        let live: Vec<TcpStream> = (0..MAX_CLIENTS)
            .map(|_| {
                let (stream, reply, _) = open_live(port);
                assert_eq!(reply.status, 200);
                stream
            })
            .collect();
        assert_eq!(wait_subscribers(&sources, MAX_CLIENTS), MAX_CLIENTS);
        // It sends nothing: the answer is written at the accept, and closing on unread bytes would reset the connection
        let mut ninth = connect(port);
        assert_eq!(read_reply(&mut ninth).status, 503);
        drop(live);
    }
}
