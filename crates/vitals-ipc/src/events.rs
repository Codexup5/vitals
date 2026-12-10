//! The health screen: the counters per day, the event feed and the minidumps.

use serde::{Deserialize, Serialize};

/// The names the core registers in `invoke_handler` and the window calls.
pub mod command {
    pub const HEALTH_OVERVIEW: &str = "health_overview";
    pub const HEALTH_EVENTS: &str = "health_events";
    pub const MINIDUMPS: &str = "minidumps";
    pub const REVEAL_MINIDUMP: &str = "reveal_minidump";
}

/// The size of a page of the event feed.
pub const EVENT_PAGE_SIZE: u32 = 50;

/// The widest chart range a command accepts.
pub const MAX_RANGE_DAYS: u32 = 366;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthOverviewArgs {
    pub days: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthEventsArgs {
    /// Empty means every kind
    pub kinds: Vec<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    /// 0-based
    pub page: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevealMinidumpArgs {
    pub name: String,
}

/// The counters of one day, or of one month in the monthly series.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayCounts {
    pub crashes: u32,
    pub bsod: u32,
    pub gpu_reset: u32,
    pub nv_container: u32,
    pub whea: u32,
    pub iommu: u32,
    pub app_crashes: u32,
    pub errors: u32,
    /// "Steam.exe ×2", most frequent first, at most three
    pub top_apps: Vec<String>,
}

/// A calendar day `2026-10-27`, or a month `2026-10`, with its counters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayRow {
    pub day: String,
    #[serde(flatten)]
    pub counts: DayCounts,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthSummary {
    /// Whole days since the last day with a crash or a BSOD; since the first recorded day when there was none
    pub days_without_crash: Option<i64>,
    pub system_drive_free_gb: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthOverview {
    pub summary: HealthSummary,
    pub first_day: Option<String>,
    pub days: Vec<DayRow>,
    pub months: Vec<DayRow>,
}

/// The kinds of the event feed and its filter, in filter order: the kinds the core recognizes, then `error`, a System
/// error of no known kind. On the wire it is the `kind` string of an [`EventRow`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FeedKind {
    Crash,
    Bsod,
    Whea,
    GpuReset,
    AppCrash,
    NvContainer,
    Iommu,
    Error,
}

impl FeedKind {
    pub const ALL: [Self; 8] = [
        Self::Crash,
        Self::Bsod,
        Self::Whea,
        Self::GpuReset,
        Self::AppCrash,
        Self::NvContainer,
        Self::Iommu,
        Self::Error,
    ];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Crash => "crash",
            Self::Bsod => "bsod",
            Self::Whea => "whea",
            Self::GpuReset => "gpuReset",
            Self::AppCrash => "appCrash",
            Self::NvContainer => "nvContainer",
            Self::Iommu => "iommu",
            Self::Error => "error",
        }
    }

    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == text)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventRow {
    /// Unix seconds
    pub time: i64,
    pub log: String,
    pub provider: String,
    pub event_id: u32,
    pub level: u8,
    /// A known kind, or `error`
    pub kind: String,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventPage {
    pub items: Vec<EventRow>,
    pub total: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Dump {
    pub name: String,
    pub size: u64,
    /// Unix seconds
    pub time: i64,
    /// The bugcheck code of the matching BSOD event, absent when the log no longer holds it
    pub code: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_row_flattens_its_counters_in_camel_case() {
        let row = DayRow {
            day: "2026-10-27".to_owned(),
            counts: DayCounts {
                gpu_reset: 2,
                ..DayCounts::default()
            },
        };
        let json = serde_json::to_value(&row).unwrap();
        assert_eq!(json["day"], "2026-10-27");
        assert_eq!(json["gpuReset"], 2);
        assert_eq!(serde_json::from_value::<DayRow>(json).unwrap(), row);
    }

    #[test]
    fn a_feed_kind_reads_back() {
        for kind in FeedKind::ALL {
            assert_eq!(FeedKind::parse(kind.as_str()), Some(kind));
        }
        assert_eq!(FeedKind::parse("reboot"), None);
    }
}
