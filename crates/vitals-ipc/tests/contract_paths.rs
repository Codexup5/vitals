//! Pins the names and the public paths of the contract: the strings the window calls, the shared limits and the
//! import of every domain from the crate root.

use vitals_ipc::{
    AlertsStatus, ApiHealth, ApiSnapshot, AutostartStatus, ClaudeStatus, CleanupReport,
    CommandErrorBody, DevicesOverview, Dump, EventPage, HealthOverview, JournalRun, LogUiErrorArgs,
    Mode, NetworkOverview, OptimizeOverview, Overview, RunnersOverview, Section, SensorsLive,
    ServicesOverview, StartupOverview, UpdatesStatus, Volume, command, event, local_api,
};

/// The constant of every command and the wire string it carries.
const PINNED: [(&str, &str); 49] = [
    (command::HEALTH_OVERVIEW, "health_overview"),
    (command::HEALTH_EVENTS, "health_events"),
    (command::MINIDUMPS, "minidumps"),
    (command::REVEAL_MINIDUMP, "reveal_minidump"),
    (command::DISKS_OVERVIEW, "disks_overview"),
    (command::SCAN_START, "scan_start"),
    (command::SCAN_STATUS, "scan_status"),
    (command::REVEAL_PATH, "reveal_path"),
    (command::CLEANUP_PREVIEW, "cleanup_preview"),
    (command::CLEANUP_RUN, "cleanup_run"),
    (command::UPDATES_STATUS, "updates_status"),
    (command::UPDATES_CHECK, "updates_check"),
    (command::UPDATES_RUN, "updates_run"),
    (command::UPDATES_TOOLS, "updates_tools"),
    (command::OPEN_UPDATE_TOOL, "open_update_tool"),
    (command::RUNNERS_PRESENT, "runners_present"),
    (command::RUNNERS_OVERVIEW, "runners_overview"),
    (command::MODE_START, "mode_start"),
    (command::MODE_STATUS, "mode_status"),
    (command::NETWORK_OVERVIEW, "network_overview"),
    (command::NETWORK_PROBE, "network_probe"),
    (command::SPEED_TEST_START, "speed_test_start"),
    (command::SPEED_TEST_STATUS, "speed_test_status"),
    (command::DEVICES_OVERVIEW, "devices_overview"),
    (command::DEVICES_SCAN, "devices_scan"),
    (command::STARTUP_OVERVIEW, "startup_overview"),
    (command::STARTUP_SET, "startup_set"),
    (command::SERVICES_OVERVIEW, "services_overview"),
    (command::SERVICE_SET, "service_set"),
    (command::ALERTS_STATUS, "alerts_status"),
    (command::ALERTS_SAVE_BOT, "alerts_save_bot"),
    (command::ALERTS_IMPORT_LEGACY, "alerts_import_legacy"),
    (command::ALERTS_FORGET_BOT, "alerts_forget_bot"),
    (command::ALERTS_TEST, "alerts_test"),
    (command::ALERTS_SET_SENDING, "alerts_set_sending"),
    (command::CLAUDE_STATUS, "claude_status"),
    (command::CLAUDE_CONNECT, "claude_connect"),
    (command::SENSORS_LIVE, "sensors_live"),
    (command::SENSORS_HISTORY, "sensors_history"),
    (command::AUTOSTART_STATUS, "autostart_status"),
    (command::AUTOSTART_SET, "autostart_set"),
    (command::OPTIMIZE_OVERVIEW, "optimize_overview"),
    (command::OPTIMIZE_PREVIEW, "optimize_preview"),
    (command::OPTIMIZE_APPLY, "optimize_apply"),
    (command::OPTIMIZE_JOURNAL, "optimize_journal"),
    (command::OPTIMIZE_REVERT, "optimize_revert"),
    (command::EXPLORER_RESTART, "explorer_restart"),
    (command::LOG_UI_ERROR, "log_ui_error"),
    (command::OVERVIEW, "overview"),
];

#[test]
fn command_names_keep_their_wire_strings() {
    for (constant, value) in PINNED {
        assert_eq!(constant, value);
    }
}

#[test]
fn command_all_lists_each_name_once() {
    let mut listed = command::ALL.to_vec();
    listed.sort_unstable();
    assert!(
        listed.windows(2).all(|pair| pair[0] != pair[1]),
        "a command name is listed twice"
    );
    let mut pinned: Vec<&str> = PINNED.iter().map(|(_, value)| *value).collect();
    pinned.sort_unstable();
    assert_eq!(listed, pinned);
}

#[test]
fn shared_values_keep_their_numbers() {
    assert_eq!(event::NAVIGATE, "navigate");
    assert_eq!(vitals_ipc::EVENT_PAGE_SIZE, 50);
    assert_eq!(vitals_ipc::MAX_RANGE_DAYS, 366);
    assert_eq!(vitals_ipc::MAX_SENSOR_HOURS, 720);
    assert_eq!(local_api::PORT, 8087);
    assert!((vitals_ipc::CPU_WARM_C - 85.0).abs() < f64::EPSILON);
    assert!((vitals_ipc::CPU_HOT_C - 95.0).abs() < f64::EPSILON);
    assert!((vitals_ipc::GPU_WARM_C - 80.0).abs() < f64::EPSILON);
    assert!((vitals_ipc::GPU_HOT_C - 90.0).abs() < f64::EPSILON);
}

fn type_ends_with<T>(name: &str) {
    assert!(
        std::any::type_name::<T>().ends_with(name),
        "{} is not {name}",
        std::any::type_name::<T>()
    );
}

#[test]
fn every_domain_is_imported_from_the_crate_root() {
    type_ends_with::<Section>("Section");
    type_ends_with::<CommandErrorBody>("CommandErrorBody");
    type_ends_with::<LogUiErrorArgs>("LogUiErrorArgs");
    type_ends_with::<HealthOverview>("HealthOverview");
    type_ends_with::<EventPage>("EventPage");
    type_ends_with::<Dump>("Dump");
    type_ends_with::<Volume>("Volume");
    type_ends_with::<CleanupReport>("CleanupReport");
    type_ends_with::<UpdatesStatus>("UpdatesStatus");
    type_ends_with::<RunnersOverview>("RunnersOverview");
    type_ends_with::<Mode>("Mode");
    type_ends_with::<NetworkOverview>("NetworkOverview");
    type_ends_with::<DevicesOverview>("DevicesOverview");
    type_ends_with::<StartupOverview>("StartupOverview");
    type_ends_with::<ServicesOverview>("ServicesOverview");
    type_ends_with::<AutostartStatus>("AutostartStatus");
    type_ends_with::<AlertsStatus>("AlertsStatus");
    type_ends_with::<ClaudeStatus>("ClaudeStatus");
    type_ends_with::<SensorsLive>("SensorsLive");
    type_ends_with::<OptimizeOverview>("OptimizeOverview");
    type_ends_with::<JournalRun>("JournalRun");
    type_ends_with::<ApiHealth>("ApiHealth");
    type_ends_with::<ApiSnapshot>("ApiSnapshot");
    type_ends_with::<Overview>("Overview");
}
