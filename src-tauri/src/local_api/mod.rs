//! The local API: a read-only HTTP/1.1 listener on `127.0.0.1` that gives a program on this PC the vitals, as the
//! window gets them. This module is pure: it reads a request head into a route or a refusal and writes the bytes of an
//! answer; the socket is `server`'s.
//!
//! `GET` only, every answer closes the connection and is not cached, no CORS header. The `Host` header must name the
//! loopback and the listener's own port, which keeps a web page from reaching the API through DNS rebinding.

pub mod server;

use vitals_ipc::SensorsLive;
use vitals_ipc::local_api::{HEALTH, LIVE, LIVE_EVENT, SNAPSHOT};

/// The longest request head read: a longer one is refused as a bad request.
pub const MAX_HEAD: usize = 8 * 1024;

/// What a request asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Health,
    Snapshot,
    Live,
}

/// Why a request is not served, with the status it gets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// 400: not HTTP/1.x, no `Host`, or a head that is too long
    BadRequest,
    /// 403: a `Host` that is not this listener on the loopback
    ForeignHost,
    /// 404
    NotFound,
    /// 405, with `Allow: GET`
    MethodNotAllowed,
    /// 503: the clients at once are at the limit
    Busy,
}

impl Refusal {
    const fn status(self) -> &'static str {
        match self {
            Self::BadRequest => "400 Bad Request",
            Self::ForeignHost => "403 Forbidden",
            Self::NotFound => "404 Not Found",
            Self::MethodNotAllowed => "405 Method Not Allowed",
            Self::Busy => "503 Service Unavailable",
        }
    }
}

/// Whether `host` is this listener: `127.0.0.1` or `localhost` with its port, in any case.
fn is_own_host(host: &str, port: u16) -> bool {
    host.split_once(':').is_some_and(|(name, number)| {
        (name.eq_ignore_ascii_case("127.0.0.1") || name.eq_ignore_ascii_case("localhost"))
            && number == port.to_string()
    })
}

/// The route of a request head (the bytes up to the blank line, which may follow), for the listener on `port`.
///
/// # Errors
///
/// The [`Refusal`] the request earns: a head that is not HTTP/1.x or has no single `Host` is a bad request, a foreign
/// `Host` is refused before the method and the path are looked at.
pub fn route(head: &[u8], port: u16) -> Result<Route, Refusal> {
    let text = std::str::from_utf8(head).map_err(|_| Refusal::BadRequest)?;
    let head = text.split("\r\n\r\n").next().unwrap_or_default();
    let mut lines = head.split("\r\n");
    let mut parts = lines.next().unwrap_or_default().split(' ');
    let (Some(method), Some(target), Some(version), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(Refusal::BadRequest);
    };
    if !matches!(version, "HTTP/1.0" | "HTTP/1.1") || method.is_empty() || target.is_empty() {
        return Err(Refusal::BadRequest);
    }
    let mut hosts = lines
        .filter_map(|line| line.split_once(':'))
        .filter(|(name, _)| name.eq_ignore_ascii_case("host"))
        .map(|(_, value)| value.trim());
    let (Some(host), None) = (hosts.next(), hosts.next()) else {
        return Err(Refusal::BadRequest);
    };
    if !is_own_host(host, port) {
        return Err(Refusal::ForeignHost);
    }
    if method != "GET" {
        return Err(Refusal::MethodNotAllowed);
    }
    match target.split('?').next().unwrap_or_default() {
        HEALTH => Ok(Route::Health),
        SNAPSHOT => Ok(Route::Snapshot),
        LIVE => Ok(Route::Live),
        _ => Err(Refusal::NotFound),
    }
}

/// An answer: the status line, the headers every answer has, the extra ones, a blank line and the body.
fn answer(status: &str, extra: &[(&str, &str)], body: &str) -> Vec<u8> {
    let mut head = format!("HTTP/1.1 {status}\r\nConnection: close\r\nCache-Control: no-store\r\n");
    for (name, value) in extra {
        head.push_str(name);
        head.push_str(": ");
        head.push_str(value);
        head.push_str("\r\n");
    }
    format!("{head}Content-Length: {}\r\n\r\n{body}", body.len()).into_bytes()
}

/// A `200` with a JSON body.
pub fn json_answer(body: &str) -> Vec<u8> {
    answer("200 OK", &[("Content-Type", "application/json")], body)
}

/// The head of the live stream: a `200` of `text/event-stream` with no length, its body ends when the connection does.
pub fn sse_head() -> Vec<u8> {
    "HTTP/1.1 200 OK\r\nConnection: close\r\nCache-Control: no-store\r\nContent-Type: text/event-stream\r\n\r\n"
        .as_bytes()
    .to_vec()
}

/// One frame of the live stream: the event, one `data:` line with the `SensorsLive` JSON, a blank line.
pub fn sse_frame(sensors: &SensorsLive) -> String {
    // A `SensorsLive` is numbers, strings and lists: it always serializes; an empty `data:` is the unreachable fallback
    let data = serde_json::to_string(sensors).unwrap_or_default();
    format!("event: {LIVE_EVENT}\ndata: {data}\n\n")
}

/// The answer to a refused request: the status and no body; `405` says what is allowed.
pub fn refusal_answer(refusal: Refusal) -> Vec<u8> {
    let extra: &[(&str, &str)] = match refusal {
        Refusal::MethodNotAllowed => &[("Allow", "GET")],
        _ => &[],
    };
    answer(refusal.status(), extra, "")
}

#[cfg(test)]
mod tests {
    use super::*;

    const PORT: u16 = 8087;

    fn get(path: &str, host: &str) -> Vec<u8> {
        format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nAccept: */*\r\n\r\n").into_bytes()
    }

    #[test]
    fn the_health_snapshot_and_live_paths_are_routes() {
        assert_eq!(
            route(&get("/api/v1/health", "127.0.0.1:8087"), PORT),
            Ok(Route::Health)
        );
        assert_eq!(
            route(&get("/api/v1/snapshot", "127.0.0.1:8087"), PORT),
            Ok(Route::Snapshot)
        );
        assert_eq!(
            route(&get("/api/v1/live", "127.0.0.1:8087"), PORT),
            Ok(Route::Live)
        );
    }

    #[test]
    fn the_host_name_and_header_name_ignore_case() {
        let head = b"GET /api/v1/health HTTP/1.1\r\nhost: LOCALHOST:8087\r\n\r\n";
        assert_eq!(route(head, PORT), Ok(Route::Health));
    }

    #[test]
    fn a_query_string_is_ignored() {
        assert_eq!(
            route(&get("/api/v1/health?x=1", "127.0.0.1:8087"), PORT),
            Ok(Route::Health)
        );
    }

    #[test]
    fn only_get_is_served() {
        for method in ["POST", "PUT", "DELETE", "HEAD"] {
            let head = format!("{method} /api/v1/health HTTP/1.1\r\nHost: 127.0.0.1:8087\r\n\r\n");
            assert_eq!(
                route(head.as_bytes(), PORT),
                Err(Refusal::MethodNotAllowed),
                "{method}"
            );
        }
    }

    #[test]
    fn an_unknown_path_is_not_found() {
        for path in ["/api/v1/nope", "/api/v1/health/", "/", "/api/v1/live/"] {
            assert_eq!(
                route(&get(path, "127.0.0.1:8087"), PORT),
                Err(Refusal::NotFound),
                "{path}"
            );
        }
    }

    #[test]
    fn a_host_that_is_not_this_listener_is_foreign() {
        for host in [
            "evil.example:8087",
            "127.0.0.1:9999",
            "127.0.0.1",
            "127.0.0.1:",
            "127.0.0.1:08087",
            "[::1]:8087",
        ] {
            assert_eq!(
                route(&get("/api/v1/health", host), PORT),
                Err(Refusal::ForeignHost),
                "{host}"
            );
        }
        // The host is judged before the path and the method
        let head = b"POST /nope HTTP/1.1\r\nHost: evil.example:8087\r\n\r\n";
        assert_eq!(route(head, PORT), Err(Refusal::ForeignHost));
    }

    #[test]
    fn a_head_that_is_not_http_is_a_bad_request() {
        let heads: [&[u8]; 8] = [
            b"GET /api/v1/health HTTP/1.1\r\n\r\n",
            b"GET /api/v1/health HTTP/1.1\r\nHost: 127.0.0.1:8087\r\nHost: 127.0.0.1:8087\r\n\r\n",
            b"GET /api/v1/health HTTP/2\r\nHost: 127.0.0.1:8087\r\n\r\n",
            b"GET /api/v1/health\r\nHost: 127.0.0.1:8087\r\n\r\n",
            b"GET /api/v1/health HTTP/1.1 extra\r\nHost: 127.0.0.1:8087\r\n\r\n",
            b"\x16\x03\x01\x02\x00\x01\x00\x01\xfc\x03\x03",
            b"",
            b"\r\n\r\n",
        ];
        for head in heads {
            assert_eq!(route(head, PORT), Err(Refusal::BadRequest), "{head:?}");
        }
    }

    #[test]
    fn bytes_after_the_head_are_not_read_as_headers() {
        let head =
            b"GET /api/v1/health HTTP/1.1\r\nHost: 127.0.0.1:8087\r\n\r\nHost: evil.example\r\n";
        assert_eq!(route(head, PORT), Ok(Route::Health));
    }

    fn text(bytes: &[u8]) -> String {
        String::from_utf8_lossy(bytes).into_owned()
    }

    #[test]
    fn a_json_answer_states_its_length_and_closes() {
        let body = r#"{"status":"ok","version":"é"}"#;
        let answer = text(&json_answer(body));
        let (head, sent) = answer.split_once("\r\n\r\n").unwrap();
        assert!(head.starts_with("HTTP/1.1 200 OK\r\n"));
        assert_eq!(sent, body);
        assert!(head.contains(&format!("Content-Length: {}", body.len())));
        assert!(head.contains("Content-Type: application/json"));
        assert!(head.contains("Connection: close"));
        assert!(head.contains("Cache-Control: no-store"));
        assert!(!head.contains("Access-Control"));
    }

    #[test]
    fn the_live_head_has_no_length_and_closes() {
        let head = text(&sse_head());
        assert!(head.starts_with("HTTP/1.1 200 OK\r\n"), "{head}");
        assert!(head.ends_with("\r\n\r\n"), "{head}");
        assert!(head.contains("Content-Type: text/event-stream\r\n"));
        assert!(head.contains("Connection: close\r\n"));
        assert!(head.contains("Cache-Control: no-store\r\n"));
        assert!(!head.contains("Content-Length"));
        assert!(!head.contains("Access-Control"));
    }

    #[test]
    fn the_frame_of_no_sensors_is_the_event_and_one_data_line() {
        let frame = sse_frame(&SensorsLive {
            reading: None,
            points: Vec::new(),
        });
        assert_eq!(
            frame,
            "event: live\ndata: {\"reading\":null,\"points\":[]}\n\n"
        );
    }

    #[test]
    fn a_refusal_has_its_status_and_no_body() {
        let cases = [
            (Refusal::BadRequest, "400 Bad Request"),
            (Refusal::ForeignHost, "403 Forbidden"),
            (Refusal::NotFound, "404 Not Found"),
            (Refusal::MethodNotAllowed, "405 Method Not Allowed"),
            (Refusal::Busy, "503 Service Unavailable"),
        ];
        for (refusal, status) in cases {
            let answer = text(&refusal_answer(refusal));
            assert!(
                answer.starts_with(&format!("HTTP/1.1 {status}\r\n")),
                "{answer}"
            );
            assert!(answer.ends_with("Content-Length: 0\r\n\r\n"), "{answer}");
            assert!(answer.contains("Connection: close\r\n"), "{answer}");
            assert!(answer.contains("Cache-Control: no-store\r\n"), "{answer}");
            assert_eq!(
                answer.contains("Allow: GET\r\n"),
                refusal == Refusal::MethodNotAllowed,
                "{answer}"
            );
        }
    }
}
