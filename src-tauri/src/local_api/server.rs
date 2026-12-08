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
use crate::sensors::{LIVE_STEP, LiveSensors};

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
