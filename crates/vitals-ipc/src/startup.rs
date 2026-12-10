//! The startup screen: programs and services that start with Windows, and the panel's own autostart.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// The names the core registers in `invoke_handler` and the window calls.
pub mod command {
    pub const STARTUP_OVERVIEW: &str = "startup_overview";
    pub const STARTUP_SET: &str = "startup_set";
    pub const SERVICES_OVERVIEW: &str = "services_overview";
    pub const SERVICE_SET: &str = "service_set";
    pub const AUTOSTART_STATUS: &str = "autostart_status";
    pub const AUTOSTART_SET: &str = "autostart_set";
}

/// Where Windows keeps a program that starts at sign-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StartupSource {
    /// `HKCU\…\Run`: this user
    UserRun,
    /// `HKLM\…\Run`: every user
    MachineRun,
    /// `HKLM\…\WOW6432Node\…\Run`: every user, a 32-bit program
    MachineRun32,
    /// The Startup folder of this user
    UserFolder,
    /// The Startup folder of every user
    MachineFolder,
}

impl StartupSource {
    pub const ALL: [Self; 5] = [
        Self::UserRun,
        Self::MachineRun,
        Self::MachineRun32,
        Self::UserFolder,
        Self::MachineFolder,
    ];

    /// Turning an entry of every user on or off needs admin rights
    #[must_use]
    pub const fn is_machine(self) -> bool {
        matches!(
            self,
            Self::MachineRun | Self::MachineRun32 | Self::MachineFolder
        )
    }
}

/// Task Manager's scale of what a program costs the sign-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ImpactLevel {
    Low,
    Medium,
    High,
}

/// What a program and the processes it started cost the first two minutes after sign-in, on average.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupImpact {
    pub level: ImpactLevel,
    pub cpu_ms: u64,
    pub disk_bytes: u64,
    /// The sign-ins it was seen in
    pub boots: u32,
}

/// What the Authenticode signature of a file says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SignatureState {
    /// Signed, by the file itself or by a Windows catalog, and the chain is trusted
    Valid,
    /// A signature is there but does not hold: the file changed, or its certificate is not trusted
    Invalid,
    Unsigned,
    /// An alias of an app of the Microsoft Store: Windows checked its package when it was installed
    StoreApp,
    /// The file the entry starts does not exist
    NoFile,
}

/// A program Windows starts at sign-in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupEntry {
    pub source: StartupSource,
    /// The value name of a Run key, or the file name in a Startup folder
    pub name: String,
    /// What Windows runs: the command of the Run value or the target and arguments of the shortcut
    pub command: String,
    pub image: Option<PathBuf>,
    pub is_enabled: bool,
    /// Unix seconds of when it was turned off, as Windows recorded it
    pub disabled_at: Option<i64>,
    pub signature: SignatureState,
    /// The subject of the signing certificate
    pub signer: Option<String>,
    /// The company of the file's version resource: what the file says of itself, not verified
    pub company: Option<String>,
    /// A part of Windows: shown, never turned off
    pub is_protected: bool,
    /// None when no recent sign-in saw it run
    pub impact: Option<StartupImpact>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupOverview {
    pub entries: Vec<StartupEntry>,
    /// The sign-ins Windows kept a trace of
    pub measured_boots: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupSetArgs {
    pub source: StartupSource,
    pub name: String,
    pub enable: bool,
}

/// How a change that may need admin rights ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ChangeOutcome {
    Done,
    /// The user said no at the UAC prompt: nothing changed
    Declined,
}

/// When Windows starts a service.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StartType {
    Automatic,
    /// Automatic, a couple of minutes after the sign-in
    AutomaticDelayed,
    /// When a program or a trigger asks for it
    Manual,
    Disabled,
}

impl StartType {
    /// Starts by itself with Windows
    #[must_use]
    pub const fn is_automatic(self) -> bool {
        matches!(self, Self::Automatic | Self::AutomaticDelayed)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ServiceState {
    Running,
    Stopped,
    /// Starting, stopping, pausing or paused
    Changing,
}

/// A Windows service, with who made it and what the panel may do with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Service {
    /// The key name: `Docker Desktop Service`, `wuauserv`
    pub name: String,
    pub display_name: String,
    pub description: Option<String>,
    pub start: StartType,
    pub state: ServiceState,
    /// The exe, or the DLL of a service hosted by `svchost.exe`
    pub image: Option<PathBuf>,
    pub signature: SignatureState,
    pub signer: Option<String>,
    pub company: Option<String>,
    /// Microsoft's or a part of Windows: shown, never changed (the brief, §1 p.15)
    pub is_microsoft: bool,
    /// The start type before the panel changed it: "Restore" brings it back
    pub changed_from: Option<StartType>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServicesOverview {
    pub services: Vec<Service>,
}

/// Off is "start when asked" (`Manual`); restore is the start type the panel saved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceSetArgs {
    pub name: String,
    pub restore: bool,
}

/// Whether the panel starts at sign-in: its value under this user's Run key, and the mark Task Manager keeps for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutostartStatus {
    pub is_enabled: bool,
    /// The exe the value starts when it is not this one: an older copy, moved or installed elsewhere
    pub other_copy: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutostartSetArgs {
    pub enable: bool,
}
