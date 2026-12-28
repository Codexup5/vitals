//! The four reading tiles of the overview as data: processor, graphics card, memory and network, each with its
//! number, the line under it and the dot chart of the last two hours. The core judges; the tile only finds the words.

use vitals_ipc::{
    CPU_WARM_C, GPU_WARM_C, NetworkPart, Overview, Probe, SensorPoint, SensorsPart, Trend,
};

use super::disks::Tone;
use super::dots::{DotsTexts, DotsView, dots_of};
use super::overview::part_text;
use super::sensors::percent;
use crate::format::{self, Figure};
use crate::i18n::Locale;
use crate::ui::icons::Icon;

const CELSIUS: &str = "°C";
const PERCENT: &str = "%";
/// The top of a chart of a share
const FULL_PCT: f64 = 100.0;
/// The lowest top of the network chart: an even line of everyday round trips stays in its lower half
const NETWORK_TOP_MS: f64 = 60.0;

/// Which reading a tile shows: each has its own icon and hue
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadingKind {
    Cpu,
    Gpu,
    Memory,
    Network,
}

impl ReadingKind {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Cpu => "cpu",
            Self::Gpu => "gpu",
            Self::Memory => "memory",
            Self::Network => "network",
        }
    }

    pub const fn icon(self) -> Icon {
        match self {
            Self::Cpu => Icon::Chip,
            Self::Gpu => Icon::Card,
            Self::Memory => Icon::Memory,
            Self::Network => Icon::Network,
        }
    }
}

/// What a tile with a reading shows
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadingReady {
    pub figure: Figure,
    pub status: String,
    /// `None`: nothing to judge the reading by
    pub tone: Option<Tone>,
    pub dots: DotsView,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadingView {
    /// The part failed or there is no fresh sample: the words that say which
    Missing(&'static str),
    Ready(ReadingReady),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    pub kind: ReadingKind,
    pub icon: Icon,
    pub title: &'static str,
    pub view: ReadingView,
}

/// The tiles in the order the page shows them.
pub fn readings_of(overview: &Overview, locale: Locale) -> [Reading; 4] {
    let texts = &locale.texts().readings;
    let sensors = overview
        .sensors
        .as_ref()
        .map_err(|body| part_text(body, locale));
    let network = overview
        .network
        .as_ref()
        .map_err(|body| part_text(body, locale));
    let fresh = sensors.and_then(|part| {
        part.sample
            .as_ref()
            .map(|sample| (part, sample))
            .ok_or(texts.no_fresh_reading)
    });
    [
        cpu(fresh, locale),
        tile(
            ReadingKind::Gpu,
            texts.gpu_temp,
            fresh.and_then(|(part, sample)| gpu(part, sample, locale)),
        ),
        tile(
            ReadingKind::Memory,
            texts.memory,
            fresh.and_then(|(part, sample)| memory(part, sample, locale)),
        ),
        tile(
            ReadingKind::Network,
            texts.network,
            network.and_then(|part| internet(part, locale)),
        ),
    ]
}

fn tile(
    kind: ReadingKind,
    title: &'static str,
    ready: Result<ReadingReady, &'static str>,
) -> Reading {
    Reading {
        kind,
        icon: kind.icon(),
        title,
        view: ready.map_or_else(ReadingView::Missing, ReadingView::Ready),
    }
}

/// The processor temperature; where none is read, the processor load under its own title.
fn cpu(fresh: Result<(&SensorsPart, &SensorPoint), &'static str>, locale: Locale) -> Reading {
    let texts = &locale.texts().readings;
    let temperature = |title, ready| tile(ReadingKind::Cpu, title, ready);
    let (part, sample) = match fresh {
        Ok(fresh) => fresh,
        Err(message) => return temperature(texts.cpu_temp, Err(message)),
    };
    if let Some(value) = sample.cpu_temp_c {
        return temperature(
            texts.cpu_temp,
            Ok(degrees(
                value,
                CPU_WARM_C,
                part.cpu_tone,
                &part.cpu_temp,
                texts.cpu_temp,
                locale,
            )),
        );
    }
    let Some(load) = sample.cpu_load_pct else {
        return temperature(texts.cpu_temp, Err(texts.no_fresh_reading));
    };
    temperature(
        texts.cpu_load,
        Ok(ReadingReady {
            figure: format::figure(load, PERCENT),
            status: texts.no_temperature.to_owned(),
            tone: None,
            dots: dots(&part.cpu_load, FULL_PCT, texts.cpu_load, PERCENT, locale),
        }),
    )
}

fn gpu(
    part: &SensorsPart,
    sample: &SensorPoint,
    locale: Locale,
) -> Result<ReadingReady, &'static str> {
    let texts = &locale.texts().readings;
    // A fresh sample without it: a card nvidia-smi does not know
    let value = sample.gpu_temp_c.ok_or(texts.no_temperature)?;
    Ok(degrees(
        value,
        GPU_WARM_C,
        part.gpu_tone,
        &part.gpu_temp,
        texts.gpu_temp,
        locale,
    ))
}

/// A temperature against its limit: the core's tone says whether it reached it.
fn degrees(
    value: f64,
    limit: f64,
    tone: Option<vitals_ipc::Tone>,
    trend: &Trend,
    title: &str,
    locale: Locale,
) -> ReadingReady {
    let texts = &locale.texts().readings;
    let status = if tone.is_some_and(vitals_ipc::Tone::is_attention) {
        texts.hot.to_owned()
    } else {
        (texts.normal_up_to)(&format!("{limit:.0}"))
    };
    ReadingReady {
        figure: format::figure(value, CELSIUS),
        status,
        tone: tone.map(ui_tone),
        dots: dots(trend, limit, title, CELSIUS, locale),
    }
}

/// The memory in use in gigabytes of its size, or in percent while Windows has not said the size. It has no norm, so
/// no tone.
fn memory(
    part: &SensorsPart,
    sample: &SensorPoint,
    locale: Locale,
) -> Result<ReadingReady, &'static str> {
    let texts = &locale.texts().readings;
    let used = sample.ram_used_pct.ok_or(texts.no_fresh_reading)?;
    let (figure, status) = part.ram_total_bytes.map_or_else(
        || {
            (
                format::figure(used, PERCENT),
                texts.memory_in_use.to_owned(),
            )
        },
        |total| {
            (
                format::gigabytes_of(total, used, locale),
                (texts.memory_of)(&format::gigabytes_of(total, FULL_PCT, locale).digits),
            )
        },
    );
    Ok(ReadingReady {
        figure,
        status,
        tone: None,
        dots: dots(&part.ram, FULL_PCT, texts.memory, PERCENT, locale),
    })
}

/// The round trip to the internet, and what was lost on the way.
fn internet(part: &NetworkPart, locale: Locale) -> Result<ReadingReady, &'static str> {
    let texts = &locale.texts().readings;
    let probe = part
        .internet
        .as_ref()
        .ok_or(locale.texts().network.no_sample)?;
    let unit = texts.milliseconds;
    let top = part
        .trend
        .slots
        .iter()
        .flatten()
        .copied()
        .fold(NETWORK_TOP_MS, f64::max);
    Ok(ReadingReady {
        figure: round_trip(probe, locale),
        status: network_status(probe, locale),
        tone: part.tone.map(ui_tone),
        dots: dots(&part.trend, top, texts.network, unit, locale),
    })
}

/// The ICMP API counts whole milliseconds, so a mean under one reads "<1".
pub fn round_trip(probe: &Probe, locale: Locale) -> Figure {
    let unit = locale.texts().readings.milliseconds;
    match probe.avg_ms {
        None => Figure {
            digits: locale.texts().common.missing.to_owned(),
            unit,
        },
        Some(value) if value < 1.0 => Figure {
            digits: "<1".to_owned(),
            unit,
        },
        Some(value) => format::figure(value, unit),
    }
}

fn network_status(probe: &Probe, locale: Locale) -> String {
    let texts = &locale.texts().readings;
    if probe.avg_ms.is_none() {
        locale.texts().network.no_reply.to_owned()
    } else if probe.loss_pct > 0.0 {
        (texts.network_loses)(&percent(probe.loss_pct))
    } else {
        texts.network_ok.to_owned()
    }
}

fn dots(trend: &Trend, top: f64, title: &str, unit: &str, locale: Locale) -> DotsView {
    let texts = &locale.texts().readings;
    dots_of(
        trend,
        top,
        DotsTexts {
            title: &(texts.over_two_hours)(title),
            lowest: texts.lowest,
            highest: texts.highest,
            now: texts.now,
            no_readings: texts.no_readings,
            unit,
        },
    )
}

/// The tone of the window for the tone the core sent.
const fn ui_tone(tone: vitals_ipc::Tone) -> Tone {
    match tone {
        vitals_ipc::Tone::Ok => Tone::Ok,
        vitals_ipc::Tone::Todo => Tone::Accent,
        vitals_ipc::Tone::Warn => Tone::Warn,
        vitals_ipc::Tone::Danger => Tone::Danger,
    }
}

#[cfg(test)]
mod tests {
    use vitals_ipc::{CommandErrorBody, CommandErrorKind, Part, Tone as Wire};

    use super::*;

    const LOCALES: [Locale; 2] = [Locale::Ru, Locale::En];
    const GIB: u64 = 1024 * 1024 * 1024;

    fn failure() -> CommandErrorBody {
        CommandErrorBody {
            kind: CommandErrorKind::Storage,
            message: "locked".to_owned(),
        }
    }

    fn sample() -> SensorPoint {
        SensorPoint {
            time: 1_700_000_000,
            cpu_load_pct: Some(12.0),
            cpu_mhz: None,
            ram_used_pct: Some(22.0),
            gpu_temp_c: Some(41.0),
            gpu_load_pct: None,
            gpu_power_w: None,
            cpu_temp_c: Some(46.0),
        }
    }

    fn trend(values: &[f64]) -> Trend {
        Trend {
            slots: values.iter().copied().map(Some).collect(),
        }
    }

    fn sensors(sample: Option<SensorPoint>) -> SensorsPart {
        SensorsPart {
            sample,
            tone: Some(Wire::Ok),
            cpu_tone: sample.and_then(|point| point.cpu_temp_c).map(|_| Wire::Ok),
            gpu_tone: sample.and_then(|point| point.gpu_temp_c).map(|_| Wire::Ok),
            ram_total_bytes: Some(64 * GIB),
            cpu_temp: trend(&[43.0]),
            cpu_load: trend(&[50.0]),
            gpu_temp: trend(&[40.0]),
            ram: trend(&[50.0]),
        }
    }

    fn probe(avg_ms: Option<f64>, loss_pct: f64) -> Probe {
        Probe {
            avg_ms,
            loss_pct,
            jitter_ms: None,
        }
    }

    fn network(internet: Option<Probe>, tone: Option<Wire>) -> NetworkPart {
        NetworkPart {
            internet,
            tone,
            trend: trend(&[30.0]),
        }
    }

    fn overview(sensors: Part<SensorsPart>, network: Part<NetworkPart>) -> Overview {
        Overview {
            errors: Err(failure()),
            disks: Err(failure()),
            runners: None,
            sensors,
            startup: Err(failure()),
            updates: Err(failure()),
            network,
            optimize: Err(failure()),
            attention: Vec::new(),
            checked_at: 1_700_000_000,
            uptime_seconds: 0,
        }
    }

    fn healthy_network() -> NetworkPart {
        network(Some(probe(Some(12.0), 0.0)), Some(Wire::Ok))
    }

    fn of_sensors(part: SensorsPart, locale: Locale) -> [Reading; 4] {
        readings_of(&overview(Ok(part), Ok(healthy_network())), locale)
    }

    fn of_network(part: NetworkPart, locale: Locale) -> ReadingReady {
        let [.., tile] = readings_of(&overview(Err(failure()), Ok(part)), locale);
        ready(&tile).clone()
    }

    fn ready(tile: &Reading) -> &ReadingReady {
        match &tile.view {
            ReadingView::Ready(ready) => ready,
            ReadingView::Missing(message) => panic!("{} is missing: {message}", tile.title),
        }
    }

    fn line(tile: &Reading) -> (&str, &str, &str, Option<Tone>) {
        let ready = ready(tile);
        (
            &ready.figure.digits,
            ready.figure.unit,
            &ready.status,
            ready.tone,
        )
    }

    fn lit(dots: &DotsView) -> usize {
        dots.lit.matches('M').count()
    }

    #[test]
    fn readings_are_four_tiles_in_order_with_their_icons_and_titles() {
        for locale in LOCALES {
            let texts = &locale.texts().readings;
            let tiles = of_sensors(sensors(Some(sample())), locale);
            assert_eq!(
                tiles.map(|tile| (tile.kind.code(), tile.icon, tile.title)),
                [
                    ("cpu", Icon::Chip, texts.cpu_temp),
                    ("gpu", Icon::Card, texts.gpu_temp),
                    ("memory", Icon::Memory, texts.memory),
                    ("network", Icon::Network, texts.network),
                ]
            );
        }
    }

    #[test]
    fn readings_of_a_calm_pc_say_the_norm() {
        for locale in LOCALES {
            let texts = &locale.texts().readings;
            let [cpu, gpu, memory, network] = of_sensors(sensors(Some(sample())), locale);
            let normal = |limit| (texts.normal_up_to)(limit);
            assert_eq!(
                line(&cpu),
                ("46", CELSIUS, normal("85").as_str(), Some(Tone::Ok))
            );
            assert_eq!(
                line(&gpu),
                ("41", CELSIUS, normal("80").as_str(), Some(Tone::Ok))
            );
            assert_eq!(
                line(&memory),
                (
                    "14",
                    locale.texts().common.gigabytes,
                    (texts.memory_of)("64").as_str(),
                    None
                )
            );
            assert_eq!(
                line(&network),
                ("12", texts.milliseconds, texts.network_ok, Some(Tone::Ok))
            );
        }
    }

    #[test]
    fn readings_at_or_over_the_limit_are_hot() {
        for locale in LOCALES {
            let hot = locale.texts().readings.hot;
            let mut part = sensors(Some(SensorPoint {
                cpu_temp_c: Some(CPU_WARM_C),
                gpu_temp_c: Some(91.0),
                ..sample()
            }));
            part.cpu_tone = Some(Wire::Warn);
            part.gpu_tone = Some(Wire::Danger);
            let [cpu, gpu, ..] = of_sensors(part, locale);
            assert_eq!(line(&cpu), ("85", CELSIUS, hot, Some(Tone::Warn)));
            assert_eq!(line(&gpu), ("91", CELSIUS, hot, Some(Tone::Danger)));
        }
    }

    #[test]
    fn readings_show_the_load_where_no_temperature_is_read() {
        for locale in LOCALES {
            let texts = &locale.texts().readings;
            let part = sensors(Some(SensorPoint {
                cpu_temp_c: None,
                ..sample()
            }));
            let [cpu, ..] = of_sensors(part, locale);
            assert_eq!(cpu.title, texts.cpu_load);
            assert_eq!(line(&cpu), ("12", PERCENT, texts.no_temperature, None));
            // 50 of 100
            assert_eq!(lit(&ready(&cpu).dots), 4);
            assert!(ready(&cpu).dots.label.contains(texts.cpu_load));
        }
    }

    #[test]
    fn readings_without_a_value_say_so() {
        for locale in LOCALES {
            let texts = &locale.texts().readings;
            let part = sensors(Some(SensorPoint {
                cpu_temp_c: None,
                cpu_load_pct: None,
                gpu_temp_c: None,
                ram_used_pct: None,
                ..sample()
            }));
            let [cpu, gpu, memory, _] = of_sensors(part, locale);
            assert_eq!(cpu.title, texts.cpu_temp);
            // The sample is fresh, so no reading of the card is on its way
            assert_eq!(gpu.view, ReadingView::Missing(texts.no_temperature));
            for tile in [cpu, memory] {
                assert_eq!(tile.view, ReadingView::Missing(texts.no_fresh_reading));
            }
        }
    }

    #[test]
    fn readings_without_a_fresh_sample_say_so() {
        for locale in LOCALES {
            let missing = ReadingView::Missing(locale.texts().readings.no_fresh_reading);
            let [cpu, gpu, memory, network] = of_sensors(sensors(None), locale);
            for tile in [cpu, gpu, memory] {
                assert_eq!(tile.view, missing);
            }
            assert!(matches!(network.view, ReadingView::Ready(_)));
        }
    }

    #[test]
    fn readings_of_a_failed_part_say_what_failed() {
        for locale in LOCALES {
            let failed = ReadingView::Missing(part_text(&failure(), locale));
            let tiles = readings_of(&overview(Err(failure()), Err(failure())), locale);
            for tile in tiles {
                assert_eq!(tile.view, failed);
            }
        }
    }

    #[test]
    fn readings_of_memory_of_an_unknown_size_are_a_share() {
        for locale in LOCALES {
            let mut part = sensors(Some(sample()));
            part.ram_total_bytes = None;
            let [_, _, memory, _] = of_sensors(part, locale);
            assert_eq!(
                line(&memory),
                ("22", PERCENT, locale.texts().readings.memory_in_use, None)
            );
        }
    }

    #[test]
    fn readings_of_the_network_say_the_loss_and_the_silence() {
        for locale in LOCALES {
            let texts = &locale.texts().readings;
            let lossy = of_network(
                network(Some(probe(Some(30.0), 4.0)), Some(Wire::Warn)),
                locale,
            );
            assert_eq!(lossy.status, (texts.network_loses)("4 %"));
            assert_eq!(lossy.tone, Some(Tone::Warn));

            let silent = of_network(
                network(Some(probe(None, 100.0)), Some(Wire::Danger)),
                locale,
            );
            assert_eq!(silent.status, locale.texts().network.no_reply);
            assert_eq!(silent.figure.digits, locale.texts().common.missing);
            assert_eq!(silent.tone, Some(Tone::Danger));

            let quick = of_network(network(Some(probe(Some(0.0), 0.0)), Some(Wire::Ok)), locale);
            assert_eq!(quick.figure.digits, "<1");
        }
    }

    #[test]
    fn readings_of_an_unmeasured_network_say_so() {
        for locale in LOCALES {
            let [.., tile] =
                readings_of(&overview(Err(failure()), Ok(network(None, None))), locale);
            assert_eq!(
                tile.view,
                ReadingView::Missing(locale.texts().network.no_sample)
            );
        }
    }

    #[test]
    fn readings_chart_each_value_against_its_top() {
        for locale in LOCALES {
            let texts = &locale.texts().readings;
            let [cpu, gpu, memory, network] = of_sensors(sensors(Some(sample())), locale);
            // 43 of 85, 40 of 80, 50 of 100 and 30 of the floor of 60 ms: half a column each
            for tile in [&cpu, &gpu, &memory, &network] {
                assert_eq!(lit(&ready(tile).dots), 4, "{}", tile.title);
            }
            let label = &ready(&cpu).dots.label;
            assert!(label.starts_with(&(texts.over_two_hours)(texts.cpu_temp)));
            assert!(label.contains(&format!("{} 43 {CELSIUS}", texts.now)));
        }
    }

    #[test]
    fn readings_raise_the_top_of_the_network_to_its_highest() {
        let mut part = healthy_network();
        part.trend = trend(&[40.0, 80.0]);
        // 40 of 80 lights 4 rows, 80 of 80 lights 8
        assert_eq!(lit(&of_network(part, Locale::En).dots), 12);
    }
}
