//! What the window frame shows: the crash streak in the title bar, the value and the badge of each section in the menu
//! and the card about this PC.

use vitals_ipc::{ErrorsPart, Overview, PartId, Tone as Wire};

use super::disks::Tone;
use super::readings::round_trip;
use super::sensors::{celsius, percent};
use crate::format;
use crate::i18n::Locale;
use crate::modules::Module;

/// The card about this PC: how long Windows has run and when the panel last looked
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PcCard {
    pub uptime: String,
    pub checked: String,
}

/// The reading beside a section in the menu; `None` for a failed part and where there is nothing to count.
pub fn nav_value(overview: &Overview, module: Module, locale: Locale) -> Option<String> {
    match module {
        Module::Errors => {
            let part = overview.errors.as_ref().ok()?;
            part.has_history.then(|| part.crash_like.to_string())
        }
        Module::Disks => {
            let volume = overview.disks.as_ref().ok()?.volume.as_ref()?;
            Some(percent(f64::from(volume.used_pct)))
        }
        Module::Runners => {
            let counted = overview.runners.as_ref()?.as_ref().ok()?.counted?;
            (counted.total > 0).then(|| format!("{}/{}", counted.online, counted.total))
        }
        Module::Sensors => {
            let part = overview.sensors.as_ref().ok()?;
            let sample = part.sample.as_ref()?;
            // A badge shows what is wrong: the graphics card alone raises the section from its danger tone
            if part.gpu_tone == Some(Wire::Danger) && !part.cpu_tone.is_some_and(Wire::is_attention)
            {
                return sample.gpu_temp_c.map(celsius);
            }
            sample
                .cpu_temp_c
                .map(celsius)
                .or_else(|| sample.cpu_load_pct.map(percent))
        }
        Module::Startup => {
            let part = overview.startup.as_ref().ok()?;
            (part.listed > 0).then(|| part.heavy.to_string())
        }
        Module::Updates => {
            let part = overview.updates.as_ref().ok()?;
            // A check that never ran has counted nothing, so its zero is not shown
            (!part.no_winget && part.checked_at.is_some()).then(|| part.pending.to_string())
        }
        Module::Network => {
            let probe = overview.network.as_ref().ok()?.internet.as_ref()?;
            let trip = round_trip(probe, locale);
            probe
                .avg_ms
                .map(|_| format!("{} {}", trip.digits, trip.unit))
        }
        Module::Optimize => {
            let part = overview.optimize.as_ref().ok()?;
            (part.offered > 0).then(|| part.todo.to_string())
        }
    }
}

/// The part of the overview a module shows.
const fn part_of(module: Module) -> PartId {
    match module {
        Module::Errors => PartId::Errors,
        Module::Disks => PartId::Disks,
        Module::Runners => PartId::Runners,
        Module::Sensors => PartId::Sensors,
        Module::Startup => PartId::Startup,
        Module::Updates => PartId::Updates,
        Module::Network => PartId::Network,
        Module::Optimize => PartId::Optimize,
    }
}

/// Whether the core lists the section for attention.
pub fn needs_attention(overview: &Overview, module: Module) -> bool {
    overview.attention.contains(&part_of(module))
}

/// The uptime in days and hours, in minutes under an hour, and the clock time of the check.
pub fn pc_card(overview: &Overview, locale: Locale) -> PcCard {
    let texts = &locale.texts().menu;
    let minutes = overview.uptime_seconds / 60;
    let (days, hours) = (minutes / (24 * 60), minutes / 60 % 24);
    let uptime = if days > 0 {
        (texts.up_days)(days, hours)
    } else if hours > 0 {
        (texts.up_hours)(hours)
    } else {
        (texts.up_minutes)(minutes)
    };
    let time = format::local_time(overview.checked_at).map_or_else(
        || locale.texts().common.missing.to_owned(),
        |time| time.format("%H:%M").to_string(),
    );
    PcCard {
        uptime,
        checked: (texts.checked_at)(&time),
    }
}

/// The status pill of the title bar: the days without a crash in the ok tone, the crash of today in the danger tone,
/// nothing while the streak is unknown (not loaded yet, or no day recorded).
pub fn title_status(errors: Option<&ErrorsPart>, locale: Locale) -> Option<(String, Tone)> {
    let texts = &locale.texts().titlebar;
    let days = errors?.days_without_crash?;
    Some(if days <= 0 {
        (texts.crash_today.to_owned(), Tone::Danger)
    } else {
        ((texts.streak)(days), Tone::Ok)
    })
}

#[cfg(test)]
mod tests {
    use chrono::{Local, TimeZone};
    use vitals_ipc::{
        CommandErrorBody, CommandErrorKind, DisksPart, NetworkPart, OptimizePart, Part, Probe,
        RunnerCount, RunnersPart, SensorPoint, SensorsPart, StartupPart, SystemVolume, Trend,
        UpdatesPart,
    };

    use super::*;

    const EN: Locale = Locale::En;
    const RU: Locale = Locale::Ru;
    const GIB: u64 = 1024 * 1024 * 1024;

    fn errors(days: Option<i64>) -> ErrorsPart {
        ErrorsPart {
            days_without_crash: days,
            has_history: days.is_some(),
            crash_like: 0,
            strip: Vec::new(),
            recent: 0,
            tone: None,
        }
    }

    fn status(days: i64, locale: Locale) -> Option<(String, Tone)> {
        title_status(Some(&errors(Some(days))), locale)
    }

    #[test]
    fn a_streak_reads_in_both_languages() {
        assert_eq!(
            status(14, Locale::Ru),
            Some(("14 дней без падений".to_owned(), Tone::Ok))
        );
        assert_eq!(
            status(14, Locale::En),
            Some(("14 days without crashes".to_owned(), Tone::Ok))
        );
    }

    #[test]
    fn one_day_is_singular() {
        assert_eq!(
            status(1, Locale::Ru),
            Some(("1 день без падений".to_owned(), Tone::Ok))
        );
        assert_eq!(
            status(1, Locale::En),
            Some(("1 day without crashes".to_owned(), Tone::Ok))
        );
    }

    #[test]
    fn the_russian_plural_follows_the_last_digits() {
        assert_eq!(status(2, Locale::Ru).unwrap().0, "2 дня без падений");
        assert_eq!(status(11, Locale::Ru).unwrap().0, "11 дней без падений");
        assert_eq!(status(21, Locale::Ru).unwrap().0, "21 день без падений");
    }

    #[test]
    fn a_crash_today_is_danger() {
        assert_eq!(
            status(0, Locale::Ru),
            Some(("Падение сегодня".to_owned(), Tone::Danger))
        );
        assert_eq!(
            status(0, Locale::En),
            Some(("Crash today".to_owned(), Tone::Danger))
        );
    }

    #[test]
    fn an_unknown_streak_shows_nothing() {
        assert_eq!(title_status(None, Locale::En), None);
        assert_eq!(title_status(Some(&errors(None)), Locale::En), None);
    }

    fn volume() -> SystemVolume {
        SystemVolume {
            letter: "C".to_owned(),
            free_bytes: 50 * GIB,
            total_bytes: 200 * GIB,
            used_pct: 75,
        }
    }

    fn disks(volume: Option<SystemVolume>) -> DisksPart {
        DisksPart {
            volume,
            tone: None,
            is_low: false,
            usage: None,
        }
    }

    fn runners(counted: Option<(u32, u32)>) -> RunnersPart {
        RunnersPart {
            counted: counted.map(|(online, total)| RunnerCount { online, total }),
            is_docker_running: true,
            tone: None,
        }
    }

    fn point(cpu_temp_c: Option<f64>, cpu_load_pct: Option<f64>) -> SensorPoint {
        SensorPoint {
            time: 0,
            cpu_load_pct,
            cpu_mhz: None,
            ram_used_pct: None,
            gpu_temp_c: None,
            gpu_load_pct: None,
            gpu_power_w: None,
            cpu_temp_c,
        }
    }

    fn sensors(sample: Option<SensorPoint>) -> SensorsPart {
        let trend = Trend { slots: Vec::new() };
        SensorsPart {
            sample,
            tone: None,
            cpu_tone: None,
            gpu_tone: None,
            ram_total_bytes: None,
            cpu_temp: trend.clone(),
            cpu_load: trend.clone(),
            gpu_temp: trend.clone(),
            ram: trend,
        }
    }

    fn startup(listed: u32, heavy: u32) -> StartupPart {
        StartupPart {
            listed,
            starting: listed,
            heavy,
            tone: None,
        }
    }

    fn updates(pending: u32, checked_at: Option<i64>, no_winget: bool) -> UpdatesPart {
        UpdatesPart {
            pending,
            is_busy: false,
            checked_at,
            no_winget,
            tone: None,
        }
    }

    fn probe(avg_ms: Option<f64>) -> Probe {
        Probe {
            avg_ms,
            loss_pct: 0.0,
            jitter_ms: None,
        }
    }

    fn network(internet: Option<Probe>) -> NetworkPart {
        NetworkPart {
            internet,
            tone: None,
            trend: Trend { slots: Vec::new() },
        }
    }

    fn optimize(todo: u32, offered: u32) -> OptimizePart {
        OptimizePart {
            todo,
            held: 0,
            offered,
            tone: None,
        }
    }

    fn answered() -> Overview {
        Overview {
            errors: Ok(ErrorsPart {
                crash_like: 4,
                ..errors(Some(12))
            }),
            disks: Ok(disks(Some(volume()))),
            runners: Some(Ok(runners(Some((2, 3))))),
            sensors: Ok(sensors(Some(point(Some(71.4), Some(30.0))))),
            startup: Ok(startup(5, 2)),
            updates: Ok(updates(6, Some(100), false)),
            network: Ok(network(Some(probe(Some(12.0))))),
            optimize: Ok(optimize(3, 8)),
            attention: Vec::new(),
            checked_at: 0,
            uptime_seconds: 0,
        }
    }

    fn failed<T>() -> Part<T> {
        Err(CommandErrorBody {
            kind: CommandErrorKind::Io,
            message: String::new(),
        })
    }

    fn values(overview: &Overview, locale: Locale) -> Vec<Option<String>> {
        Module::ALL
            .into_iter()
            .map(|module| nav_value(overview, module, locale))
            .collect()
    }

    fn some(values: [&str; 8]) -> Vec<Option<String>> {
        values
            .into_iter()
            .map(|value| Some(value.to_owned()))
            .collect()
    }

    #[test]
    fn each_section_shows_its_value_in_both_languages() {
        let overview = answered();
        assert_eq!(
            values(&overview, EN),
            some(["4", "75 %", "2/3", "71 °C", "2", "6", "12 ms", "3"])
        );
        assert_eq!(
            nav_value(&overview, Module::Disks, RU),
            Some("75 %".to_owned())
        );
        assert_eq!(
            nav_value(&overview, Module::Network, RU),
            Some("12 мс".to_owned())
        );
    }

    #[test]
    fn a_hot_card_is_the_value_of_the_sensors() {
        let mut part = sensors(Some(point(None, Some(10.0))));
        part.gpu_tone = Some(Wire::Danger);
        if let Some(sample) = part.sample.as_mut() {
            sample.gpu_temp_c = Some(92.0);
        }
        let mut overview = answered();
        overview.sensors = Ok(part);
        assert_eq!(
            nav_value(&overview, Module::Sensors, EN),
            Some("92 °C".to_owned())
        );
    }

    #[test]
    fn the_sensors_show_the_load_without_a_temperature() {
        let overview = Overview {
            sensors: Ok(sensors(Some(point(None, Some(30.0))))),
            ..answered()
        };
        for locale in [EN, RU] {
            assert_eq!(
                nav_value(&overview, Module::Sensors, locale),
                Some("30 %".to_owned())
            );
        }
    }

    #[test]
    fn a_counted_zero_is_a_value() {
        let overview = Overview {
            errors: Ok(errors(Some(12))),
            startup: Ok(startup(5, 0)),
            updates: Ok(updates(0, Some(100), false)),
            optimize: Ok(optimize(0, 8)),
            ..answered()
        };
        for module in [
            Module::Errors,
            Module::Startup,
            Module::Updates,
            Module::Optimize,
        ] {
            for locale in [EN, RU] {
                assert_eq!(nav_value(&overview, module, locale), Some("0".to_owned()));
            }
        }
    }

    #[test]
    fn a_failed_part_gives_no_value() {
        let overview = Overview {
            errors: failed(),
            disks: failed(),
            runners: Some(failed()),
            sensors: failed(),
            startup: failed(),
            updates: failed(),
            network: failed(),
            optimize: failed(),
            ..answered()
        };
        for locale in [EN, RU] {
            assert_eq!(values(&overview, locale), vec![None; 8]);
        }
    }

    #[test]
    fn nothing_to_count_gives_no_value() {
        let overview = Overview {
            errors: Ok(errors(None)),
            disks: Ok(disks(None)),
            runners: None,
            sensors: Ok(sensors(None)),
            startup: Ok(startup(0, 0)),
            updates: Ok(updates(0, None, false)),
            network: Ok(network(None)),
            optimize: Ok(optimize(0, 0)),
            ..answered()
        };
        for locale in [EN, RU] {
            assert_eq!(values(&overview, locale), vec![None; 8]);
        }
    }

    #[test]
    fn an_empty_reading_gives_no_value() {
        let overview = Overview {
            runners: Some(Ok(runners(None))),
            sensors: Ok(sensors(Some(point(None, None)))),
            updates: Ok(updates(0, Some(100), true)),
            network: Ok(network(Some(probe(None)))),
            ..answered()
        };
        for module in [
            Module::Runners,
            Module::Sensors,
            Module::Updates,
            Module::Network,
        ] {
            for locale in [EN, RU] {
                assert_eq!(nav_value(&overview, module, locale), None);
            }
        }
        let empty = Overview {
            runners: Some(Ok(runners(Some((0, 0))))),
            ..answered()
        };
        assert_eq!(nav_value(&empty, Module::Runners, EN), None);
    }

    #[test]
    fn the_sections_of_the_attention_list_need_attention() {
        let overview = Overview {
            attention: vec![PartId::Network, PartId::Disks],
            ..answered()
        };
        let listed: Vec<Module> = Module::ALL
            .into_iter()
            .filter(|module| needs_attention(&overview, *module))
            .collect();
        assert_eq!(listed, [Module::Disks, Module::Network]);
        assert!(!needs_attention(&answered(), Module::Disks));
    }

    #[test]
    fn the_badge_has_its_word_in_both_languages() {
        assert_eq!(EN.texts().menu.needs_attention, "Needs attention");
        assert_eq!(RU.texts().menu.needs_attention, "Требует внимания");
    }

    fn uptime(seconds: u64, locale: Locale) -> String {
        let overview = Overview {
            uptime_seconds: seconds,
            ..answered()
        };
        pc_card(&overview, locale).uptime
    }

    #[test]
    fn the_uptime_reads_in_days_and_hours() {
        let seconds = 3 * 86_400 + 4 * 3600 + 59 * 60;
        assert_eq!(uptime(seconds, EN), "Up for 3 d 4 h");
        assert_eq!(uptime(seconds, RU), "Работает 3 д 4 ч");
        assert_eq!(uptime(86_400, EN), "Up for 1 d 0 h");
        assert_eq!(uptime(86_399, EN), "Up for 23 h");
        assert_eq!(uptime(3600, RU), "Работает 1 ч");
    }

    #[test]
    fn under_an_hour_the_uptime_reads_in_minutes() {
        assert_eq!(uptime(3599, EN), "Up for 59 min");
        assert_eq!(uptime(3599, RU), "Работает 59 мин");
        assert_eq!(uptime(0, EN), "Up for 0 min");
    }

    #[test]
    fn the_card_shows_the_clock_time_of_the_check() {
        let checked_at = Local
            .with_ymd_and_hms(2026, 12, 28, 14, 5, 40)
            .unwrap()
            .timestamp();
        let overview = Overview {
            checked_at,
            ..answered()
        };
        assert_eq!(pc_card(&overview, EN).checked, "Checked at 14:05");
        assert_eq!(pc_card(&overview, RU).checked, "Проверено в 14:05");
    }
}
