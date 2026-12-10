#![forbid(unsafe_code)]

#[cfg(windows)]
mod alert_check;
mod app_paths;
mod collector;
mod commands;
mod elevated;
mod local_api;
mod logging;
mod mcp;
mod tray;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};

use chrono::{Local, Utc};
use tauri::{AppHandle, Emitter as _, Manager, RunEvent};
use vitals_core::{network, sensors};
use vitals_ipc::{Section, SensorPoint};

use crate::collector::Collector;
use vitals_store::Storage;

pub const MAIN_WINDOW: &str = "main";

/// The starts that need no panel: an admin action under UAC, Claude's MCP server, the status line. Each runs and ends.
fn run_without_panel(args: &[String]) -> Option<ExitCode> {
    if let Some(code) = elevated::handle(args) {
        return Some(code);
    }
    #[cfg(windows)]
    match args.get(1).map(String::as_str) {
        Some(mcp::FLAG) => return Some(panel_db().map_or(ExitCode::FAILURE, mcp::tools::run)),
        Some(STATUS_FLAG) => return Some(print_status()),
        _ => {}
    }
    None
}

/// Starts the panel: the log, the tray icon, the collector thread, the main window hidden to the tray on close.
pub fn run() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if let Some(code) = run_without_panel(&args) {
        return code;
    }
    // The start at sign-in stays in the tray: it builds no window, any other start builds and shows it
    let is_autostart = args
        .iter()
        .any(|arg| arg == vitals_core::startup::autostart::FLAG);
    // A second start shows the panel that runs and ends here
    #[cfg(windows)]
    let Some(instance) = vitals_win::instance::claim(!is_autostart) else {
        return ExitCode::SUCCESS;
    };
    let built = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::log_ui_error,
            commands::health_overview,
            commands::health_events,
            commands::minidumps,
            commands::reveal_minidump,
            commands::disks::disks_overview,
            commands::disks::scan_start,
            commands::disks::scan_status,
            commands::disks::reveal_path,
            commands::disks::cleanup_preview,
            commands::disks::cleanup_run,
            commands::updates::updates_status,
            commands::updates::updates_check,
            commands::updates::updates_run,
            commands::updates::updates_tools,
            commands::updates::open_update_tool,
            commands::runners::runners_present,
            commands::runners::runners_overview,
            commands::runners::mode_start,
            commands::runners::mode_status,
            commands::network::network_overview,
            commands::network::network_probe,
            commands::network::devices_overview,
            commands::network::devices_scan,
            commands::network::speed_test_start,
            commands::network::speed_test_status,
            commands::startup::startup_overview,
            commands::startup::startup_set,
            commands::startup::services_overview,
            commands::startup::service_set,
            commands::alerts::alerts_status,
            commands::alerts::alerts_save_bot,
            commands::alerts::alerts_import_legacy,
            commands::alerts::alerts_forget_bot,
            commands::alerts::alerts_test,
            commands::alerts::alerts_set_sending,
            commands::claude::claude_status,
            commands::claude::claude_connect,
            commands::sensors::sensors_live,
            commands::sensors::sensors_history,
            commands::startup::autostart_status,
            commands::startup::autostart_set,
            commands::optimize::optimize_overview,
            commands::optimize::optimize_preview,
            commands::optimize::optimize_apply,
            commands::optimize::optimize_journal,
            commands::optimize::optimize_revert,
            commands::optimize::explorer_restart
        ])
        .setup(move |app| {
            #[cfg(windows)]
            {
                let handle = app.handle().clone();
                instance.on_show(move || {
                    if let Err(error) = show_main_window(&handle) {
                        tracing::error!("could not show the window: {error}");
                    }
                });
            }
            start_panel(app, is_autostart)
        })
        .build(tauri::generate_context!());
    let app = match built {
        Ok(app) => app,
        Err(error) => {
            tracing::error!("the panel did not start: {error}");
            return ExitCode::FAILURE;
        }
    };
    // Closing the window ends it and its WebView2, most of the panel's memory; the panel stays in the tray, and only
    // Quit in the tray menu (an exit with a code) ends it
    app.run(|_, event| {
        if let RunEvent::ExitRequested {
            code: None, api, ..
        } = event
        {
            api.prevent_exit();
        }
    });
    ExitCode::SUCCESS
}

/// The state of the commands, the tray, the samplers and the collector; the window is built unless the start is the
/// one at sign-in.
fn start_panel(app: &tauri::App, is_autostart: bool) -> Result<(), Box<dyn std::error::Error>> {
    let data_dir = app_paths::ensure_data_dir()?;
    logging::init(&data_dir);
    let devices = std::sync::Arc::<network::devices::DevicesJob>::default();
    let live_sensors = std::sync::Arc::<sensors::LiveSensors>::default();
    app.manage(commands::AppState {
        db_path: data_dir.join(vitals_store::DB_FILE),
        data_dir: data_dir.clone(),
        scan: std::sync::Arc::default(),
        plan: std::sync::Mutex::default(),
        updates: std::sync::Arc::default(),
        mode: std::sync::Arc::default(),
        speed: std::sync::Arc::default(),
        devices: std::sync::Arc::clone(&devices),
        sensors: std::sync::Arc::clone(&live_sensors),
    });
    let is_russian = vitals_win::system::ui_language_is_russian();
    tray::create(app.handle(), is_russian)?;
    #[cfg(windows)]
    settle_autostart(&data_dir.join(vitals_store::DB_FILE));
    if !is_autostart {
        show_main_window(app.handle())?;
    }
    start_network_sampler(data_dir.clone(), devices);
    #[cfg(windows)]
    start_sensor_sampler(data_dir.clone());
    #[cfg(windows)]
    start_local_api(live_sensors);
    start_collector(app.handle().clone(), data_dir, is_russian);
    Ok(())
}

/// Opens the local API on the loopback. It is an extra: a port that is taken is logged and the panel goes on.
#[cfg(windows)]
fn start_local_api(live_sensors: std::sync::Arc<sensors::LiveSensors>) {
    let sources = local_api::server::Sources {
        sensors: live_sensors,
        start_sampler: vitals_win::sensors::start_live,
        volumes: vitals_win::disks::volumes,
        version: env!("CARGO_PKG_VERSION"),
    };
    if let Err(error) = local_api::server::start(sources) {
        tracing::error!("the local API did not start: {error}");
    }
}

pub const STATUS_FLAG: &str = "--status";
/// The runners of the last check and the last sample of the sensors count only this long: Docker stopped or the
/// panel closed, they are not said
const FRESH_SECONDS: i64 = 15 * 60;

/// The database of the panel, without creating anything.
fn panel_db() -> Option<PathBuf> {
    app_paths::data_dir_from(std::env::var_os("APPDATA"))
        .ok()
        .map(|dir| dir.join(vitals_store::DB_FILE))
        .filter(|path| path.is_file())
}

/// The runners of the last check, when it was recent.
fn fresh_runners(storage: &Storage, now: i64) -> Option<(u32, u32)> {
    let text = storage.setting(vitals_core::alerts::RUNNERS_KEY).ok()??;
    let seen: serde_json::Value = serde_json::from_str(&text).ok()?;
    let at = seen.get("at")?.as_i64()?;
    let count = |key: &str| {
        seen.get(key)?
            .as_u64()
            .and_then(|value| u32::try_from(value).ok())
    };
    (now - at <= FRESH_SECONDS).then_some((count("online")?, count("total")?))
}

/// The last sample of the sensors, when it was recent.
fn fresh_sensor_sample(storage: &Storage, now: i64) -> Option<SensorPoint> {
    let point = storage.latest_sensor_sample().ok()??;
    (now - point.time <= FRESH_SECONDS).then_some(point)
}

/// The internet probe of the last sample, when that sample was recent: `None` without one.
fn fresh_latency(storage: &Storage, now: i64) -> Option<tray::Latency> {
    let samples = storage.net_samples_since(now - FRESH_SECONDS).ok()?;
    samples.last().map(|sample| {
        sample
            .internet
            .avg_ms
            .map_or(tray::Latency::NoAnswer, tray::Latency::Answered)
    })
}

/// What the tray menu says after a collector pass.
fn tray_readings(storage: &Storage, summary: collector::HealthSummary) -> tray::Readings {
    let now = Utc::now().timestamp();
    tray::Readings {
        summary,
        sensors: fresh_sensor_sample(storage, now),
        latency: fresh_latency(storage, now),
        runners: fresh_runners(storage, now),
    }
}

/// `vitals.exe --status`: one line for the status line of Claude Code, from the database in milliseconds.
#[cfg(windows)]
fn print_status() -> ExitCode {
    use std::io::Write as _;

    let Some(storage) = panel_db().and_then(|path| Storage::open(&path).ok()) else {
        return ExitCode::FAILURE;
    };
    let Ok(summary) = collector::summary_from(&storage, Local::now().date_naive()) else {
        return ExitCode::FAILURE;
    };
    let now = Utc::now().timestamp();
    let line = tray::status_line(
        &summary,
        fresh_runners(&storage, now),
        fresh_sensor_sample(&storage, now).as_ref(),
        vitals_win::system::ui_language_is_russian(),
    );
    if writeln!(std::io::stdout(), "{line}").is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// The first start of a release decides the start at sign-in once: on where the old OLEGPC collector lived, off
/// elsewhere. A debug build decides nothing: it would point Windows at `target\debug`.
#[cfg(windows)]
fn settle_autostart(db_path: &Path) {
    use vitals_core::startup::autostart;

    if cfg!(debug_assertions) {
        return;
    }
    let Ok(storage) = Storage::open(db_path) else {
        return;
    };
    let is_decided = storage
        .setting(autostart::DECIDED_KEY)
        .ok()
        .flatten()
        .is_some();
    if is_decided {
        return;
    }
    if autostart::turns_on_at_first_start(is_decided, legacy_health_json().is_some()) {
        let turned_on = std::env::current_exe()
            .map_err(|error| error.to_string())
            .and_then(|exe| {
                vitals_win::startup::set_autostart(true, &exe, Utc::now().timestamp())
                    .map_err(|error| error.to_string())
            });
        match turned_on {
            Ok(()) => tracing::info!("autostart is on: the old OLEGPC collector lives here"),
            Err(error) => {
                tracing::warn!("autostart did not turn on: {error}");
                return;
            }
        }
    }
    if let Err(error) = storage.set_setting(autostart::DECIDED_KEY, "1") {
        tracing::warn!("the autostart decision was not kept: {error}");
    }
}

/// The old PowerShell collector's history, imported once per day it lacks (stage 8 retires that collector).
fn legacy_health_json() -> Option<PathBuf> {
    if app_paths::e2e_root().is_some() {
        return None;
    }
    let profile = std::env::var_os("USERPROFILE")?;
    let path = Path::new(&profile)
        .join(".olegpc")
        .join("health")
        .join("health.json");
    path.is_file().then_some(path)
}

/// The summary and the fresh readings into the tooltip and the menu; without the reader only the summary is known.
fn show_in_tray(
    app: &AppHandle,
    reader: Option<&Storage>,
    summary: collector::HealthSummary,
    is_russian: bool,
) {
    let readings = match reader {
        Some(storage) => tray_readings(storage, summary),
        None => tray::Readings {
            summary,
            sensors: None,
            latency: None,
            runners: None,
        },
    };
    tray::refresh(app, &readings, is_russian);
}

fn start_collector(app: AppHandle, data_dir: PathBuf, is_russian: bool) {
    let spawned = std::thread::Builder::new()
        .name("collector".to_owned())
        .spawn(move || {
            let storage = match Storage::open(&data_dir.join(vitals_store::DB_FILE)) {
                Ok(storage) => storage,
                Err(error) => {
                    tracing::error!("the database did not open, the collector is off: {error}");
                    return;
                }
            };
            if let Some(path) = legacy_health_json() {
                match vitals_store::import::import_file(&storage, &path) {
                    Ok(report) => tracing::info!(
                        "health.json: {} days imported, {} skipped",
                        report.imported,
                        report.skipped
                    ),
                    Err(error) => tracing::warn!("health.json was not imported: {error}"),
                }
            }
            // The tray reads the fresh readings on a connection of its own: the collector keeps the first
            let reader = Storage::open(&data_dir.join(vitals_store::DB_FILE)).ok();
            let mut collector = Collector::new(storage);
            let db_path = data_dir.join(vitals_store::DB_FILE);
            loop {
                match collector.run_once(Utc::now()) {
                    Ok(summary) => {
                        show_in_tray(&app, reader.as_ref(), summary, is_russian);
                        #[cfg(windows)]
                        alert_check::check(&db_path, &data_dir, is_russian, Utc::now().timestamp());
                    }
                    Err(error) => {
                        tracing::error!("the collector run failed: {error}");
                        if let Ok(summary) = collector.summary(Local::now().date_naive()) {
                            show_in_tray(&app, reader.as_ref(), summary, is_russian);
                        }
                    }
                }
                std::thread::sleep(collector::INTERVAL);
            }
        });
    if let Err(error) = spawned {
        tracing::error!("the collector thread did not start: {error}");
    }
}

/// A scan of the network, kept in the database; a failure is logged, the next scan tries again.
pub(crate) fn store_devices(db_path: &Path) {
    #[cfg(windows)]
    let seen = vitals_win::network::scan();
    #[cfg(not(windows))]
    let seen: Vec<network::devices::Seen> = Vec::new();
    let stored = Storage::open(db_path)
        .and_then(|mut storage| storage.put_seen(&seen, Utc::now().timestamp()));
    match stored {
        Ok(()) => tracing::info!("network scan: {} devices", seen.len()),
        Err(error) => tracing::warn!("the network scan was not saved: {error}"),
    }
}

/// Measures the way out every five minutes, as the collector counts events: the network chart needs no open window.
/// Every hour it also looks for the devices of the network, so a new one shows up without a click.
fn start_network_sampler(data_dir: PathBuf, devices: std::sync::Arc<network::devices::DevicesJob>) {
    /// Twelve rounds of five minutes
    const SCAN_EVERY: u32 = 12;
    let spawned = std::thread::Builder::new()
        .name("network".to_owned())
        .spawn(move || {
            let storage = match Storage::open(&data_dir.join(vitals_store::DB_FILE)) {
                Ok(storage) => storage,
                Err(error) => {
                    tracing::error!(
                        "the database did not open, the network sampler is off: {error}"
                    );
                    return;
                }
            };
            let db_path = data_dir.join(vitals_store::DB_FILE);
            let mut round = 0_u32;
            loop {
                if round.is_multiple_of(SCAN_EVERY) {
                    devices.run_once(|| store_devices(&db_path));
                }
                round = round.wrapping_add(1);
                let now = Utc::now().timestamp();
                #[cfg(windows)]
                if let Some(sample) = vitals_win::network::sample(now)
                    && let Err(error) = storage.put_net_sample(&sample)
                {
                    tracing::warn!("the network sample was not saved: {error}");
                }
                if let Err(error) =
                    storage.prune_net_samples(now - network::KEEP_DAYS * 24 * 60 * 60)
                {
                    tracing::warn!("old network samples were not pruned: {error}");
                }
                std::thread::sleep(collector::INTERVAL);
            }
        });
    if let Err(error) = spawned {
        tracing::error!("the network sampler did not start: {error}");
    }
}

/// Samples the sensors every five minutes for their history, as the collector counts events: the processor's
/// counters stay open on this thread, so a sample's load is the mean of the five minutes before it.
#[cfg(windows)]
fn start_sensor_sampler(data_dir: PathBuf) {
    let spawned = std::thread::Builder::new()
        .name("sensors".to_owned())
        .spawn(move || {
            let storage = match Storage::open(&data_dir.join(vitals_store::DB_FILE)) {
                Ok(storage) => storage,
                Err(error) => {
                    tracing::error!(
                        "the database did not open, the sensors sampler is off: {error}"
                    );
                    return;
                }
            };
            let reader = vitals_win::sensors::Reader::open();
            std::thread::sleep(sensors::FIRST_INTERVAL);
            loop {
                let now = Utc::now().timestamp();
                let point = sensors::point_of(&reader.read(now));
                if let Err(error) = storage.put_sensor_sample(&point) {
                    tracing::warn!("the sensors sample was not saved: {error}");
                }
                if let Err(error) =
                    storage.prune_sensor_samples(now - sensors::KEEP_DAYS * 24 * 60 * 60)
                {
                    tracing::warn!("old sensors samples were not pruned: {error}");
                }
                std::thread::sleep(collector::INTERVAL);
            }
        });
    if let Err(error) = spawned {
        tracing::error!("the sensors sampler did not start: {error}");
    }
}

/// A build of the window is on its way: a second click waits for it rather than building another
static IS_BUILDING: AtomicBool = AtomicBool::new(false);

/// Shows the window on the screen it was left on, built again from the config when it was closed.
pub(crate) fn show_main_window<R: tauri::Runtime>(app: &tauri::AppHandle<R>) -> tauri::Result<()> {
    open_window(app, None)
}

/// Shows the window on a section: an open window is told to navigate, a closed one is built on that route, since an
/// event sent before the page loads would be lost.
pub(crate) fn show_section<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    section: Section,
) -> tauri::Result<()> {
    open_window(app, Some(section))
}

/// Building waits for the main thread, so it runs on a thread of its own: a tray click arrives on the main thread,
/// where that wait would never end (wry#583).
fn open_window<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    section: Option<Section>,
) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        window.unminimize()?;
        window.show()?;
        window.set_focus()?;
        if let Some(section) = section {
            app.emit_to(MAIN_WINDOW, vitals_ipc::event::NAVIGATE, section.id())?;
        }
        return Ok(());
    }
    if IS_BUILDING.swap(true, Ordering::SeqCst) {
        return Ok(());
    }
    let app = app.clone();
    let spawned = std::thread::Builder::new()
        .name("window".to_owned())
        .spawn(move || {
            let built = app
                .config()
                .app
                .windows
                .iter()
                .find(|config| config.label == MAIN_WINDOW)
                .map(|config| {
                    let mut config = config.clone();
                    if let Some(section) = section {
                        config.url = tauri::WebviewUrl::App(section.path().into());
                    }
                    tauri::WebviewWindowBuilder::from_config(&app, &config)
                        .and_then(tauri::WebviewWindowBuilder::build)
                });
            IS_BUILDING.store(false, Ordering::SeqCst);
            match built {
                Some(Ok(window)) => {
                    if let Err(error) = window.show().and_then(|()| window.set_focus()) {
                        tracing::error!("could not show the window: {error}");
                    }
                }
                Some(Err(error)) => tracing::error!("the window was not built: {error}"),
                None => tracing::error!("the config has no {MAIN_WINDOW} window"),
            }
        });
    if let Err(error) = spawned {
        IS_BUILDING.store(false, Ordering::SeqCst);
        return Err(error.into());
    }
    Ok(())
}
