use tauri::menu::{IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Runtime};
use vitals_ipc::{Section, SensorPoint};

use crate::collector::HealthSummary;

const TRAY_ID: &str = "vitals";
const MENU_OPEN: &str = "open";
const MENU_QUIT: &str = "quit";
const SECTION_PREFIX: &str = "section:";

/// What the tray menu says: the summary and the readings that have fresh data; a missing one is left out.
pub struct Readings {
    pub summary: HealthSummary,
    pub sensors: Option<SensorPoint>,
    /// `None` without a fresh sample
    pub latency: Option<Latency>,
    /// Online and total
    pub runners: Option<(u32, u32)>,
}

/// The internet probe of the last fresh network sample.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Latency {
    /// The mean round trip, in milliseconds
    Answered(f64),
    NoAnswer,
}

/// The tray icon: a left click or "Open" shows the window, "Quit" ends the panel, a section opens the window on it; the
/// tooltip is the mini summary and the first rows of the menu are the readings.
pub fn create<R: Runtime>(app: &AppHandle<R>, is_russian: bool) -> tauri::Result<TrayIcon<R>> {
    let menu = build_menu(app, &[], is_russian)?;
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("Vitals")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| handle_menu(app, &event))
        .on_tray_icon_event(|tray, event| handle_click(tray, &event));
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)
}

/// Sets the tooltip and a new menu: the rows are rebuilt, not edited.
pub fn refresh<R: Runtime>(app: &AppHandle<R>, readings: &Readings, is_russian: bool) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    if let Err(error) = tray.set_tooltip(Some(tooltip_text(&readings.summary, is_russian))) {
        tracing::warn!("could not set the tray tooltip: {error}");
    }
    let rows = reading_rows(readings, is_russian);
    match build_menu(app, &rows, is_russian) {
        Ok(menu) => {
            if let Err(error) = tray.set_menu(Some(menu)) {
                tracing::warn!("could not set the tray menu: {error}");
            }
        }
        Err(error) => tracing::warn!("could not build the tray menu: {error}"),
    }
}

/// The disabled rows, a separator, the "Sections" submenu, a separator, Open and Quit.
fn build_menu<R: Runtime>(
    app: &AppHandle<R>,
    rows: &[String],
    is_russian: bool,
) -> tauri::Result<Menu<R>> {
    let (sections_text, open_text, quit_text) = if is_russian {
        ("Разделы", "Открыть Vitals", "Выход")
    } else {
        ("Sections", "Open Vitals", "Quit")
    };
    let reading_items = rows
        .iter()
        .enumerate()
        .map(|(index, row)| {
            MenuItem::with_id(app, format!("row:{index}"), row, false, None::<&str>)
        })
        .collect::<tauri::Result<Vec<_>>>()?;
    let section_items = Section::ALL
        .into_iter()
        .map(|section| {
            MenuItem::with_id(
                app,
                format!("{SECTION_PREFIX}{}", section.id()),
                section_label(section, is_russian),
                true,
                None::<&str>,
            )
        })
        .collect::<tauri::Result<Vec<_>>>()?;
    let section_refs: Vec<&dyn IsMenuItem<R>> = section_items
        .iter()
        .map(|item| item as &dyn IsMenuItem<R>)
        .collect();
    let sections = Submenu::with_items(app, sections_text, true, &section_refs)?;
    let open = MenuItem::with_id(app, MENU_OPEN, open_text, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, MENU_QUIT, quit_text, true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let closing_separator = PredefinedMenuItem::separator(app)?;

    let mut items: Vec<&dyn IsMenuItem<R>> = Vec::new();
    for item in &reading_items {
        items.push(item);
    }
    if !reading_items.is_empty() {
        items.push(&separator);
    }
    items.push(&sections);
    items.push(&closing_separator);
    items.push(&open);
    items.push(&quit);
    Menu::with_items(app, &items)
}

/// The labels of the sidebar, as the window writes them.
const fn section_label(section: Section, is_russian: bool) -> &'static str {
    match (section, is_russian) {
        (Section::Overview, true) => "Обзор",
        (Section::Overview, false) => "Overview",
        (Section::Errors, true) => "Ошибки и падения",
        (Section::Errors, false) => "Errors and crashes",
        (Section::Disks, true) => "Диски и очистка",
        (Section::Disks, false) => "Disks and cleanup",
        (Section::Runners, true) => "Раннеры и Docker",
        (Section::Runners, false) => "Runners and Docker",
        (Section::Sensors, true) => "Датчики",
        (Section::Sensors, false) => "Sensors",
        (Section::Startup, true) => "Автозагрузка и службы",
        (Section::Startup, false) => "Startup and services",
        (Section::Updates, true) => "Обновления",
        (Section::Updates, false) => "Updates",
        (Section::Network, true) => "Сеть",
        (Section::Network, false) => "Network",
        (Section::Optimize, true) => "Оптимизация",
        (Section::Optimize, false) => "Optimization",
        (Section::Settings, true) => "Настройки",
        (Section::Settings, false) => "Settings",
    }
}

/// The section a menu id names (`section:<id>`).
fn section_of_menu_id(id: &str) -> Option<Section> {
    id.strip_prefix(SECTION_PREFIX).and_then(Section::parse)
}

/// The reading rows of the menu; a reading with no fresh data gives no row.
pub fn reading_rows(readings: &Readings, is_russian: bool) -> Vec<String> {
    let mut rows = Vec::new();
    let (cpu_name, gpu_name, net_name) = if is_russian {
        ("Процессор", "Видеокарта", "Сеть")
    } else {
        ("CPU", "GPU", "Network")
    };
    if let Some(point) = &readings.sensors {
        let mut cpu = Vec::new();
        if let Some(temp) = point.cpu_temp_c {
            cpu.push(format!("{temp:.0} °C"));
        }
        if let Some(load) = point.cpu_load_pct {
            cpu.push(if is_russian {
                format!("загрузка {load:.0} %")
            } else {
                format!("load {load:.0} %")
            });
        }
        if !cpu.is_empty() {
            rows.push(format!("{cpu_name}: {}", cpu.join(", ")));
        }
        if let Some(temp) = point.gpu_temp_c {
            rows.push(format!("{gpu_name}: {temp:.0} °C"));
        }
    }
    if let Some(latency) = readings.latency {
        rows.push(match (latency, is_russian) {
            (Latency::Answered(ms), true) => format!("{net_name}: {ms:.0} мс"),
            (Latency::Answered(ms), false) => format!("{net_name}: {ms:.0} ms"),
            (Latency::NoAnswer, true) => format!("{net_name}: нет ответа"),
            (Latency::NoAnswer, false) => format!("{net_name}: no answer"),
        });
    }
    if let Some(days) = readings.summary.days_without_crash {
        rows.push(days_text(days, is_russian));
    }
    if let Some(free) = readings.summary.system_drive_free_gb {
        rows.push(free_text(free, is_russian));
    }
    if let Some((online, total)) = readings.runners {
        rows.push(if is_russian {
            format!("Раннеры: {online} из {total} в сети")
        } else {
            format!("Runners: {online} of {total} online")
        });
    }
    rows
}

fn russian_days(count: i64) -> &'static str {
    match (count % 10, count % 100) {
        (1, 11) | (2..=4, 12..=14) | (0 | 5..=9, _) => "дней",
        (1, _) => "день",
        _ => "дня",
    }
}

/// "Vitals · 14 дней без падений · C: 207.6 ГБ свободно"; a part with no data yet is left out.
/// The line of `vitals.exe --status` for the status line of Claude Code: the tooltip and, when known, the runners and
/// the temperatures of the last sample of the sensors.
pub fn status_line(
    summary: &HealthSummary,
    runners: Option<(u32, u32)>,
    sensors: Option<&SensorPoint>,
    is_russian: bool,
) -> String {
    let mut parts = vec![tooltip_text(summary, is_russian)];
    if let Some((online, total)) = runners {
        let word = if is_russian {
            "раннеры"
        } else {
            "runners"
        };
        parts.push(format!("{word} {online}/{total}"));
    }
    if let Some(point) = sensors {
        for (chip, temp) in [("CPU", point.cpu_temp_c), ("GPU", point.gpu_temp_c)] {
            if let Some(temp) = temp {
                parts.push(format!("{chip} {temp:.0} °C"));
            }
        }
    }
    parts.join(" · ")
}

fn days_text(days: i64, is_russian: bool) -> String {
    if is_russian {
        format!("{days} {} без падений", russian_days(days))
    } else {
        format!(
            "{days} {} without crashes",
            if days == 1 { "day" } else { "days" }
        )
    }
}

fn free_text(free: f64, is_russian: bool) -> String {
    if is_russian {
        format!("C: {} ГБ свободно", format!("{free:.1}").replace('.', ","))
    } else {
        format!("C: {free:.1} GB free")
    }
}

pub fn tooltip_text(summary: &HealthSummary, is_russian: bool) -> String {
    let mut parts = vec!["Vitals".to_owned()];
    if let Some(days) = summary.days_without_crash {
        parts.push(days_text(days, is_russian));
    }
    if let Some(free) = summary.system_drive_free_gb {
        parts.push(free_text(free, is_russian));
    }
    parts.join(" · ")
}

fn handle_menu<R: Runtime>(app: &AppHandle<R>, event: &MenuEvent) {
    match event.id.as_ref() {
        MENU_OPEN => show(app),
        MENU_QUIT => app.exit(0),
        id => {
            if let Some(section) = section_of_menu_id(id)
                && let Err(error) = crate::show_section(app, section)
            {
                tracing::error!("could not open the section: {error}");
            }
        }
    }
}

fn handle_click<R: Runtime>(tray: &TrayIcon<R>, event: &TrayIconEvent) {
    if let &TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        ..
    } = event
    {
        show(tray.app_handle());
    }
}

fn show<R: Runtime>(app: &AppHandle<R>) {
    if let Err(error) = crate::show_main_window(app) {
        tracing::error!("could not show the window: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn russian_plural_of_days() {
        let forms: Vec<&str> = [0, 1, 2, 4, 5, 11, 12, 14, 21, 22, 25, 101, 111]
            .into_iter()
            .map(russian_days)
            .collect();
        assert_eq!(
            forms,
            [
                "дней", "день", "дня", "дня", "дней", "дней", "дней", "дней", "день", "дня",
                "дней", "день", "дней"
            ]
        );
    }

    #[test]
    fn tooltip_in_both_languages_and_without_data() {
        let summary = HealthSummary {
            days_without_crash: Some(14),
            system_drive_free_gb: Some(207.6),
        };
        assert_eq!(
            tooltip_text(&summary, true),
            "Vitals · 14 дней без падений · C: 207,6 ГБ свободно"
        );
        assert_eq!(
            tooltip_text(&summary, false),
            "Vitals · 14 days without crashes · C: 207.6 GB free"
        );
        let empty = HealthSummary {
            days_without_crash: None,
            system_drive_free_gb: None,
        };
        assert_eq!(tooltip_text(&empty, true), "Vitals");
    }

    fn readings(
        sensors: Option<SensorPoint>,
        latency: Option<Latency>,
        runners: Option<(u32, u32)>,
    ) -> Readings {
        Readings {
            summary: HealthSummary {
                days_without_crash: Some(14),
                system_drive_free_gb: Some(207.6),
            },
            sensors,
            latency,
            runners,
        }
    }

    fn full_sample() -> SensorPoint {
        SensorPoint {
            cpu_load_pct: Some(23.0),
            ..sample(Some(61.4), Some(41.6))
        }
    }

    #[test]
    fn the_rows_in_both_languages() {
        let all = readings(
            Some(full_sample()),
            Some(Latency::Answered(26.2)),
            Some((5, 5)),
        );
        assert_eq!(
            reading_rows(&all, true),
            [
                "Процессор: 61 °C, загрузка 23 %",
                "Видеокарта: 42 °C",
                "Сеть: 26 мс",
                "14 дней без падений",
                "C: 207,6 ГБ свободно",
                "Раннеры: 5 из 5 в сети"
            ]
        );
        assert_eq!(
            reading_rows(&all, false),
            [
                "CPU: 61 °C, load 23 %",
                "GPU: 42 °C",
                "Network: 26 ms",
                "14 days without crashes",
                "C: 207.6 GB free",
                "Runners: 5 of 5 online"
            ]
        );
    }

    #[test]
    fn the_processor_row_reads_the_temperature_or_the_load_alone() {
        let temp_only = SensorPoint {
            cpu_load_pct: None,
            ..sample(Some(61.4), None)
        };
        assert_eq!(
            reading_rows(&readings(Some(temp_only), None, None), true)[0],
            "Процессор: 61 °C"
        );
        let load_only = SensorPoint {
            cpu_load_pct: Some(23.0),
            ..sample(None, None)
        };
        assert_eq!(
            reading_rows(&readings(Some(load_only), None, None), true)[0],
            "Процессор: загрузка 23 %"
        );
        assert_eq!(
            reading_rows(&readings(Some(load_only), None, None), false)[0],
            "CPU: load 23 %"
        );
    }

    #[test]
    fn a_missing_reading_gives_no_row() {
        let mut none = readings(None, None, None);
        none.summary = HealthSummary {
            days_without_crash: None,
            system_drive_free_gb: None,
        };
        assert_eq!(reading_rows(&none, true), Vec::<String>::new());
        assert_eq!(reading_rows(&none, false), Vec::<String>::new());
        // A sample with no reading in it gives no row either
        let blank = SensorPoint {
            cpu_load_pct: None,
            ..sample(None, None)
        };
        assert_eq!(
            reading_rows(&readings(Some(blank), None, None), false).len(),
            2
        );
    }

    #[test]
    fn a_probe_with_no_answer_gives_the_no_answer_row() {
        let silent = readings(None, Some(Latency::NoAnswer), None);
        assert_eq!(reading_rows(&silent, true)[0], "Сеть: нет ответа");
        assert_eq!(reading_rows(&silent, false)[0], "Network: no answer");
    }

    #[test]
    fn a_section_menu_id_reads_back_to_its_section() {
        for section in Section::ALL {
            assert_eq!(
                section_of_menu_id(&format!("{SECTION_PREFIX}{}", section.id())),
                Some(section)
            );
        }
        assert_eq!(section_of_menu_id("section:nope"), None);
        assert_eq!(section_of_menu_id(MENU_OPEN), None);
    }

    fn sample(cpu_temp_c: Option<f64>, gpu_temp_c: Option<f64>) -> SensorPoint {
        SensorPoint {
            time: 0,
            cpu_load_pct: Some(10.0),
            cpu_mhz: None,
            ram_used_pct: None,
            gpu_temp_c,
            gpu_load_pct: None,
            gpu_power_w: None,
            cpu_temp_c,
        }
    }

    #[test]
    fn the_status_line_adds_the_runners_and_the_temperatures() {
        let summary = HealthSummary {
            days_without_crash: Some(1),
            system_drive_free_gb: Some(233.9),
        };
        assert_eq!(
            status_line(
                &summary,
                Some((5, 5)),
                Some(&sample(Some(61.4), Some(41.6))),
                false
            ),
            "Vitals · 1 day without crashes · C: 233.9 GB free · runners 5/5 · CPU 61 °C · GPU 42 °C"
        );
        // Without LibreHardwareMonitor only the card is known
        assert_eq!(
            status_line(&summary, None, Some(&sample(None, Some(27.0))), true),
            "Vitals · 1 день без падений · C: 233,9 ГБ свободно · GPU 27 °C"
        );
        assert_eq!(
            status_line(&summary, None, None, false),
            tooltip_text(&summary, false)
        );
    }
}
