//! The read-only local API: the loopback port, the routes and the name of the SSE event. The agent, the docs and the
//! panel share these constants.

use serde::{Deserialize, Serialize};

use crate::{SensorsLive, Volume};

/// The TCP port of the API on 127.0.0.1. Fixed: 8085 is the `LibreHardwareMonitor` web server, 8086 and 8088 are
/// taken by `InfluxDB`.
pub const PORT: u16 = 8087;
/// `GET`: liveness and the version, an `ApiHealth`.
pub const HEALTH: &str = "/api/v1/health";
/// `GET`: the sensors and the volumes at this moment, an `ApiSnapshot`.
pub const SNAPSHOT: &str = "/api/v1/snapshot";
/// `GET`: a Server-Sent Events stream, a `SensorsLive` every two seconds.
pub const LIVE: &str = "/api/v1/live";
/// The `event:` field of every frame of the `LIVE` stream.
pub const LIVE_EVENT: &str = "live";

/// The state the health route reports. One variant today: a panel that answers is a panel that is up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ApiStatus {
    Ok,
}

/// The body of `local_api::HEALTH`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiHealth {
    pub status: ApiStatus,
    /// The version of the panel (`version` of `[workspace.package]`).
    pub version: String,
}

/// The body of `local_api::SNAPSHOT`: the sensors as the window gets them and the fixed drives. The physical disks are
/// left out: reading them opens a WMI connection per call.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiSnapshot {
    /// The version of the panel (`version` of `[workspace.package]`).
    pub version: String,
    pub sensors: SensorsLive,
    pub volumes: Vec<Volume>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::local_api;

    #[test]
    fn local_api_health_serializes_exactly_and_reads_back() {
        let health = ApiHealth {
            status: ApiStatus::Ok,
            version: "0.1.0".to_owned(),
        };
        let json = serde_json::to_string(&health).unwrap();
        assert_eq!(json, r#"{"status":"ok","version":"0.1.0"}"#);
        assert_eq!(serde_json::from_str::<ApiHealth>(&json).unwrap(), health);
    }

    #[test]
    fn local_api_snapshot_serializes_exactly_and_reads_back() {
        let snapshot = ApiSnapshot {
            version: "0.1.0".to_owned(),
            sensors: SensorsLive {
                reading: None,
                points: Vec::new(),
            },
            volumes: vec![Volume {
                letter: "C".to_owned(),
                label: "System".to_owned(),
                total_bytes: 1000,
                free_bytes: 250,
            }],
        };
        let json = serde_json::to_string(&snapshot).unwrap();
        assert_eq!(
            json,
            r#"{"version":"0.1.0","sensors":{"reading":null,"points":[]},"volumes":[{"letter":"C","label":"System","totalBytes":1000,"freeBytes":250}]}"#
        );
        assert_eq!(
            serde_json::from_str::<ApiSnapshot>(&json).unwrap(),
            snapshot
        );
    }

    #[test]
    fn local_api_port_and_paths_are_fixed() {
        assert_eq!(local_api::PORT, 8087);
        assert_eq!(local_api::HEALTH, "/api/v1/health");
        assert_eq!(local_api::SNAPSHOT, "/api/v1/snapshot");
        assert_eq!(local_api::LIVE, "/api/v1/live");
        assert_eq!(local_api::LIVE_EVENT, "live");
    }
}
