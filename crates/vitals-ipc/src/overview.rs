//! The overview screen: one answer that gathers a part for each of the other screens.
//!
//! Each part is its own `Result`, so one failing source leaves the rest shown, and the window computes no tone: the
//! core judges every part and names the ones that need attention.

use serde::{Deserialize, Serialize};

use crate::network::Probe;
use crate::sensors::SensorPoint;
use crate::shell::CommandErrorBody;

/// The names the core registers in `invoke_handler` and the window calls.
pub mod command {
    pub const OVERVIEW: &str = "overview";
}

/// How a part reads at a glance; the core decides it, the window only draws it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Tone {
    /// Nothing to do
    Ok,
    /// Something to do, nothing wrong
    Todo,
    /// Worth a look
    Warn,
    /// Needs action now
    Danger,
}

impl Tone {
    /// The tones that put a part on the attention list: a warning and a danger.
    #[must_use]
    pub const fn is_attention(self) -> bool {
        matches!(self, Self::Warn | Self::Danger)
    }
}

/// The parts of the overview, in the order it shows them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PartId {
    Errors,
    Disks,
    Runners,
    Sensors,
    Startup,
    Updates,
    Network,
    Optimize,
}

/// One part of the overview: what its source read, or why it could not. Serde writes it `{"Ok":…}` or `{"Err":…}`.
pub type Part<T> = Result<T, CommandErrorBody>;

/// The answer of the overview command.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub errors: Part<ErrorsPart>,
    pub disks: Part<DisksPart>,
    /// `None`: there are no runners on this PC
    pub runners: Option<Part<RunnersPart>>,
    pub sensors: Part<SensorsPart>,
    pub startup: Part<StartupPart>,
    pub updates: Part<UpdatesPart>,
    pub network: Part<NetworkPart>,
    pub optimize: Part<OptimizePart>,
    /// The parts whose tone is a warning or a danger: the dangers first, each in the order of [`PartId`]
    pub attention: Vec<PartId>,
}

/// The crash streak and the crash-like events of the errors screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorsPart {
    /// Whole days since the last crash-like event; `None` while there is no history to count from
    pub days_without_crash: Option<i64>,
    /// The health log holds any history
    pub has_history: bool,
    /// Crash-like events in the window the screen counts
    pub crash_like: u32,
    /// `None`: nothing to judge
    pub tone: Option<Tone>,
}

/// The system drive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemVolume {
    /// The drive letter, as Windows writes it
    pub letter: String,
    pub free_bytes: u64,
    /// 0 to 100
    pub used_pct: u8,
}

/// The disks screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisksPart {
    /// `None`: the system drive was not found
    pub volume: Option<SystemVolume>,
    /// `None`: nothing to judge
    pub tone: Option<Tone>,
}

/// How many of the runners answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunnerCount {
    pub online: u32,
    pub total: u32,
}

/// The runners screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunnersPart {
    /// `None`: the runners could not be counted
    pub counted: Option<RunnerCount>,
    pub is_docker_running: bool,
    /// `None`: nothing to judge
    pub tone: Option<Tone>,
}

/// The sensors screen.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SensorsPart {
    /// The latest point; `None` before the first reading
    pub sample: Option<SensorPoint>,
    /// `None`: nothing to judge
    pub tone: Option<Tone>,
}

/// The startup screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupPart {
    /// Entries the screen lists
    pub listed: u32,
    /// Entries that start with Windows
    pub starting: u32,
    /// Entries that slow the start down
    pub heavy: u32,
    /// `None`: nothing to judge
    pub tone: Option<Tone>,
}

/// The updates screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatesPart {
    /// Updates waiting to be installed
    pub pending: u32,
    /// A check or an install is running
    pub is_busy: bool,
    /// Unix seconds of the last check; `None` when it never ran
    pub checked_at: Option<i64>,
    /// `winget` is not on this PC
    pub no_winget: bool,
    /// `None`: nothing to judge
    pub tone: Option<Tone>,
}

/// The network screen.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkPart {
    /// The probe of the internet; `None` before the first one
    pub internet: Option<Probe>,
    /// `None`: nothing to judge
    pub tone: Option<Tone>,
}

/// The optimize screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OptimizePart {
    /// Tweaks still to apply
    pub todo: u32,
    /// Base settings already in place
    pub held: u32,
    /// Tweaks the screen offers in all
    pub offered: u32,
    /// `None`: nothing to judge
    pub tone: Option<Tone>,
}

/// What fills the system drive, in shares that with its free space sum to its size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskUsage {
    /// Windows and programs: the used space no other share claims
    pub system_bytes: u64,
    /// Code and developer tools
    pub code_bytes: u64,
    /// Documents, media and the other folders of the user
    pub files_bytes: u64,
    /// What the safe cleanup candidates hold
    pub reclaim_bytes: u64,
    /// The cleanup may free less than `reclaim_bytes`
    pub is_upper_bound: bool,
    /// Unix seconds of the end of the scan the shares come from
    pub scanned_at: i64,
}

/// A reading over the last two hours.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Trend {
    /// Five-minute slots, the oldest first; `None` where nothing was read
    pub slots: Vec<Option<f64>>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::CommandErrorKind;

    #[test]
    fn is_attention() {
        assert!(!Tone::Ok.is_attention());
        assert!(!Tone::Todo.is_attention());
        assert!(Tone::Warn.is_attention());
        assert!(Tone::Danger.is_attention());
    }

    fn fixture() -> Overview {
        Overview {
            errors: Err(CommandErrorBody {
                kind: CommandErrorKind::Storage,
                message: "locked".to_owned(),
            }),
            disks: Ok(DisksPart {
                volume: Some(SystemVolume {
                    letter: "C".to_owned(),
                    free_bytes: 250,
                    used_pct: 75,
                }),
                tone: Some(Tone::Ok),
            }),
            runners: None,
            sensors: Ok(SensorsPart {
                sample: None,
                tone: None,
            }),
            startup: Ok(StartupPart {
                listed: 3,
                starting: 2,
                heavy: 1,
                tone: Some(Tone::Warn),
            }),
            updates: Ok(UpdatesPart {
                pending: 0,
                is_busy: false,
                checked_at: None,
                no_winget: true,
                tone: None,
            }),
            network: Ok(NetworkPart {
                internet: None,
                tone: None,
            }),
            optimize: Ok(OptimizePart {
                todo: 2,
                held: 1,
                offered: 3,
                tone: Some(Tone::Todo),
            }),
            attention: vec![PartId::Startup],
        }
    }

    const JSON: &str = r#"{"errors":{"Err":{"kind":"storage","message":"locked"}},"disks":{"Ok":{"volume":{"letter":"C","freeBytes":250,"usedPct":75},"tone":"ok"}},"runners":null,"sensors":{"Ok":{"sample":null,"tone":null}},"startup":{"Ok":{"listed":3,"starting":2,"heavy":1,"tone":"warn"}},"updates":{"Ok":{"pending":0,"isBusy":false,"checkedAt":null,"noWinget":true,"tone":null}},"network":{"Ok":{"internet":null,"tone":null}},"optimize":{"Ok":{"todo":2,"held":1,"offered":3,"tone":"todo"}},"attention":["startup"]}"#;

    #[test]
    fn overview_serializes_exactly_and_reads_back() {
        let overview = fixture();
        assert_eq!(serde_json::to_string(&overview).unwrap(), JSON);
        let back: Overview = serde_json::from_str(JSON).unwrap();
        assert_eq!(back, overview);
    }
}
