//! The disks screen: volumes, physical drives, the scan, the treemap and the cleanup.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// The names the core registers in `invoke_handler` and the window calls.
pub mod command {
    pub const DISKS_OVERVIEW: &str = "disks_overview";
    pub const SCAN_START: &str = "scan_start";
    pub const SCAN_STATUS: &str = "scan_status";
    pub const REVEAL_PATH: &str = "reveal_path";
    pub const CLEANUP_PREVIEW: &str = "cleanup_preview";
    pub const CLEANUP_RUN: &str = "cleanup_run";
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevealPathArgs {
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Volume {
    pub letter: String,
    pub label: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DiskHealth {
    Healthy,
    Warning,
    Unhealthy,
    Unknown,
}

/// What Windows reports for a physical drive: its own health verdict and the reliability counters it exposes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhysicalDisk {
    pub name: String,
    pub media: String,
    pub size_bytes: u64,
    pub health: DiskHealth,
    pub temperature_c: Option<u32>,
    /// Percent of the rated endurance used (`NVMe` "percentage used"); 0 for a new drive
    pub wear_percent: Option<u32>,
    pub power_on_hours: Option<u64>,
}

/// The treemap categories of the brief, §4, in legend order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Category {
    DocumentsMedia,
    DevTools,
    CodeProjects,
    Sdks,
    AiModels,
    PackageCaches,
    System,
    Other,
}

impl Category {
    pub const ALL: [Self; 8] = [
        Self::DocumentsMedia,
        Self::DevTools,
        Self::CodeProjects,
        Self::Sdks,
        Self::AiModels,
        Self::PackageCaches,
        Self::System,
        Self::Other,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Group {
    Safe,
    Review,
}

/// The cleanup candidates of the brief, §3: the whitelist first, then the ones to review one by one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CandidateKind {
    /// `%TEMP%` files older than seven days, `%TEMP%\claude` excluded
    UserTemp,
    /// `C:\Windows\Temp` older than seven days: an admin action
    WindowsTemp,
    PnpmStore,
    NpmCache,
    DockerDangling,
    DockerBuildCache,
    NextCache,
    Turbo,
    ShaderCache,
    StaleNodeModules,
    DockerUnusedImages,
    Vhdx,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    pub id: String,
    pub group: Group,
    pub kind: CandidateKind,
    pub path: Option<PathBuf>,
    pub bytes: u64,
    /// The size is what the folder holds; the command frees only part of it (pnpm prune, npm verify, hard links)
    pub is_upper_bound: bool,
    /// Unix seconds
    pub last_modified: Option<i64>,
    pub needs_admin: bool,
}

impl Candidate {
    #[must_use]
    pub fn new(group: Group, kind: CandidateKind, path: Option<PathBuf>, bytes: u64) -> Self {
        let id = match &path {
            Some(path) => format!("{kind:?}:{}", path.display()),
            None => format!("{kind:?}"),
        };
        Self {
            id,
            group,
            kind,
            path,
            bytes,
            is_upper_bound: false,
            last_modified: None,
            needs_admin: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tile {
    pub path: PathBuf,
    /// The path from the home, `AppData\Local\pnpm`
    pub label: String,
    pub bytes: u64,
    pub category: Category,
    /// Several small folders of one category shown as one tile
    pub is_rest: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    /// Unix seconds
    pub finished_at: i64,
    pub home: PathBuf,
    pub total_bytes: u64,
    pub files: u64,
    pub links: u64,
    pub unreadable: u64,
    pub tiles: Vec<Tile>,
    pub candidates: Vec<Candidate>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisksOverview {
    pub volumes: Vec<Volume>,
    pub physical_disks: Vec<PhysicalDisk>,
    pub scan: Option<ScanResult>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanStatus {
    pub is_running: bool,
    pub files: u64,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CleanupPreviewArgs {
    /// The candidate ids of the latest scan the user checked
    pub ids: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupRunArgs {
    pub plan_id: u64,
}

/// How a candidate gets cleaned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CleanupHow {
    /// The files listed by the preview are deleted
    Files,
    /// The tool that owns the cache cleans it (`pnpm store prune`, `docker image prune`)
    Command,
    /// The panel does not do it: compacting a disk image needs Docker and WSL stopped
    Manual,
    /// The candidate is not where its kind may be cleaned, or in a place the panel never touches
    Refused,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewItem {
    pub candidate_id: String,
    pub kind: CandidateKind,
    pub how: CleanupHow,
    /// The files the run will delete; 0 for a command
    pub files: u64,
    /// What the files hold, or the size the scan saw for a command
    pub bytes: u64,
    pub needs_admin: bool,
}

/// The snapshot a run executes: the same list, whatever appears or changes after it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupPreview {
    pub plan_id: u64,
    pub items: Vec<PreviewItem>,
}

/// What became of the files of a cleanup.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupTally {
    pub deleted: u64,
    /// Open in a program, or locked by Windows
    pub busy: u64,
    /// Written, replaced or gone since the preview
    pub changed: u64,
    /// Outside the root, or in a place the panel never touches
    pub refused: u64,
    pub freed: u64,
}

impl CleanupTally {
    pub fn add(&mut self, other: Self) {
        self.deleted += other.deleted;
        self.busy += other.busy;
        self.changed += other.changed;
        self.refused += other.refused;
        self.freed += other.freed;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CleanupOutcome {
    Done,
    /// Windows asked for admin rights and the user said no: nothing ran
    Declined,
    /// The tool failed or is not installed
    Failed,
    /// Manual or refused: nothing to run
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupItemReport {
    pub candidate_id: String,
    pub kind: CandidateKind,
    pub outcome: CleanupOutcome,
    pub tally: CleanupTally,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupReport {
    /// Unix seconds
    pub finished_at: i64,
    pub items: Vec<CleanupItemReport>,
    pub total: CleanupTally,
}
