//! The sensors screen: the live reading and the history of the processor, the memory, the cards and the fans.

use serde::{Deserialize, Serialize};

/// The names the core registers in `invoke_handler` and the window calls.
pub mod command {
    pub const SENSORS_LIVE: &str = "sensors_live";
    pub const SENSORS_HISTORY: &str = "sensors_history";
}

/// The widest history of the sensors a command accepts: the core keeps a month.
pub const MAX_SENSOR_HOURS: u32 = 30 * 24;

/// NVIDIA cards slow down near 90 °C; from 80 the case is worth a look
pub const GPU_WARM_C: f64 = 80.0;
pub const GPU_HOT_C: f64 = 90.0;
/// Ryzen 7000 and 9000 boost up to 95 °C by design and Intel throttles at 100: from 95 the processor is at its limit
pub const CPU_WARM_C: f64 = 85.0;
pub const CPU_HOT_C: f64 = 95.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SensorsHistoryArgs {
    pub hours: u32,
}

/// The processor as Windows' performance counters see it, over the interval since the reading before; its temperature
/// and power come from `LibreHardwareMonitor`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CpuReading {
    pub name: Option<String>,
    /// 0 to 100, the utilization Task Manager shows
    pub load_pct: Option<f64>,
    /// The effective clock: the base one times the performance the counters measured
    pub mhz: Option<f64>,
    pub base_mhz: Option<f64>,
    /// Tctl/Tdie of AMD, the package of Intel
    pub temp_c: Option<f64>,
    /// The package power
    pub power_w: Option<f64>,
}

/// A fan of the board or of a cooler as `LibreHardwareMonitor` names it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FanReading {
    pub name: String,
    pub rpm: f64,
}

/// A graphics card as `nvidia-smi` reads it; a value the card does not report is absent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GpuReading {
    pub name: String,
    pub temp_c: Option<f64>,
    pub load_pct: Option<f64>,
    pub power_w: Option<f64>,
    pub power_limit_w: Option<f64>,
    pub fan_pct: Option<f64>,
    pub core_mhz: Option<f64>,
    pub memory_mhz: Option<f64>,
    /// Mebibytes, as `nvidia-smi` counts them
    pub vram_used_mb: Option<f64>,
    pub vram_total_mb: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SensorReading {
    /// Unix seconds
    pub time: i64,
    pub cpu: CpuReading,
    pub ram_used_bytes: Option<u64>,
    pub ram_total_bytes: Option<u64>,
    /// Empty without an NVIDIA card
    pub gpus: Vec<GpuReading>,
    /// The fans that spin or spun since `LibreHardwareMonitor` started, not the cards' ones
    pub fans: Vec<FanReading>,
    /// `LibreHardwareMonitor` answered: the temperature and the power of the processor and the fans come from it
    pub has_lhm: bool,
}

/// A point of a sensors chart: one live reading, or one five-minute sample of the history. The card is the first one.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SensorPoint {
    /// Unix seconds
    pub time: i64,
    pub cpu_load_pct: Option<f64>,
    pub cpu_mhz: Option<f64>,
    pub ram_used_pct: Option<f64>,
    pub gpu_temp_c: Option<f64>,
    pub gpu_load_pct: Option<f64>,
    pub gpu_power_w: Option<f64>,
    pub cpu_temp_c: Option<f64>,
}

/// The live sensors: the latest reading and the points of the last ten minutes, oldest first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SensorsLive {
    pub reading: Option<SensorReading>,
    pub points: Vec<SensorPoint>,
}
