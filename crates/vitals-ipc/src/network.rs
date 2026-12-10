//! The network screen: adapters, probes, the speed test and the devices of the local network.

use serde::{Deserialize, Serialize};

/// The names the core registers in `invoke_handler` and the window calls.
pub mod command {
    pub const NETWORK_OVERVIEW: &str = "network_overview";
    pub const NETWORK_PROBE: &str = "network_probe";
    pub const SPEED_TEST_START: &str = "speed_test_start";
    pub const SPEED_TEST_STATUS: &str = "speed_test_status";
    pub const DEVICES_OVERVIEW: &str = "devices_overview";
    pub const DEVICES_SCAN: &str = "devices_scan";
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AdapterKind {
    Ethernet,
    Wifi,
    Other,
}

/// A network adapter that is up and has a gateway: the way out of this PC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Adapter {
    pub name: String,
    pub description: String,
    pub kind: AdapterKind,
    /// The link speed the adapter negotiated, bits per second
    pub link_bps: Option<u64>,
    pub address: Option<String>,
    pub gateway: Option<String>,
}

/// A burst of pings to one host: the mean round trip, the share lost, the jitter between consecutive replies.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Probe {
    pub avg_ms: Option<f64>,
    /// 0 to 100
    pub loss_pct: f64,
    pub jitter_ms: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetSample {
    /// Unix seconds
    pub time: i64,
    /// None when the PC had no gateway
    pub gateway: Option<Probe>,
    pub internet: Probe,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkOverview {
    pub adapters: Vec<Adapter>,
    /// The samples of the last day, oldest first
    pub samples: Vec<NetSample>,
    /// The host pinged for the internet
    pub internet_host: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeedResult {
    /// Bytes per second; none when the transfer failed
    pub down: Option<u64>,
    pub up: Option<u64>,
    /// Unix seconds
    pub finished_at: i64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeedStatus {
    pub is_running: bool,
    pub last: Option<SpeedResult>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DeviceRole {
    /// This PC
    This,
    /// The router: the gateway of the way out
    Gateway,
    Other,
}

/// A device of the local network, as the scans saw it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    /// `dc:51:93:a5:61:44`
    pub mac: String,
    pub ip: String,
    pub name: Option<String>,
    /// The maker of its network card by the IEEE registry
    pub maker: Option<String>,
    /// A MAC the device made up (phones and tablets do per network): it has no maker
    pub is_random_mac: bool,
    pub role: DeviceRole,
    /// Unix seconds
    pub first_seen: i64,
    pub last_seen: i64,
    /// Seen by the last scan
    pub is_online: bool,
    /// First seen within the last week, after the first scan of the panel
    pub is_new: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DevicesOverview {
    /// The online first, then by address
    pub devices: Vec<Device>,
    /// Unix seconds of the last scan
    pub last_scan: Option<i64>,
    pub is_scanning: bool,
}
