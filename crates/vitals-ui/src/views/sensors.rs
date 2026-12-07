//! The sensors screen: the counters of the latest reading, a chart of the load or the temperature over the live ten
//! minutes or the history, and the readings of the processor, the memory, each card and the fans.

use vitals_ipc::{FanReading, GpuReading, SensorPoint, SensorReading, SensorsLive};

use crate::format;
use crate::i18n::Locale;
use crate::views::chart::{AreaChart, ChartInput, Plot, SeriesInput, area_chart, nice_ceiling};
use crate::views::disks::Tone;
use crate::views::network::{
    BOTTOM, CHART_HEIGHT, CHART_WIDTH, LEFT, Point, Stat, Stretch, TOP, Tick, TimeLabel,
    stretches_of,
};

/// Both metrics draw on 0–100: percent of load, degrees Celsius a chip never passes
const SCALE: f64 = 100.0;
const LIVE_STEP_SECONDS: i64 = 2;
const HISTORY_STEP_SECONDS: i64 = 5 * 60;
/// NVIDIA cards slow down near 90 °C; from 80 the case is worth a look
const GPU_WARM_C: f64 = 80.0;
const GPU_HOT_C: f64 = 90.0;
/// Ryzen 7000 and 9000 boost up to 95 °C by design and Intel throttles at 100: from 95 the processor is at its limit
const CPU_WARM_C: f64 = 85.0;
const CPU_HOT_C: f64 = 95.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Span {
    Live,
    Day,
    Week,
}

impl Span {
    pub const ALL: [Self; 3] = [Self::Live, Self::Day, Self::Week];

    /// The hours of history the span asks the core for; the live span draws the live points
    pub const fn hours(self) -> Option<u32> {
        match self {
            Self::Live => None,
            Self::Day => Some(24),
            Self::Week => Some(7 * 24),
        }
    }

    const fn seconds(self) -> i64 {
        match self {
            Self::Live => 10 * 60,
            Self::Day => 24 * 60 * 60,
            Self::Week => 7 * 24 * 60 * 60,
        }
    }

    const fn step(self) -> i64 {
        match self {
            Self::Live => LIVE_STEP_SECONDS,
            Self::Day | Self::Week => HISTORY_STEP_SECONDS,
        }
    }

    pub const fn label(self, locale: Locale) -> &'static str {
        let texts = &locale.texts().sensors;
        match self {
            Self::Live => texts.span_live,
            Self::Day => texts.span_day,
            Self::Week => texts.span_week,
        }
    }

    fn time_label(self, seconds: i64, locale: Locale) -> String {
        format::local_time(seconds).map_or_else(String::new, |time| match self {
            Self::Live => time.format("%H:%M:%S").to_string(),
            Self::Day => time.format("%H:%M").to_string(),
            Self::Week => format::calendar_day(&time.format("%Y-%m-%d").to_string(), locale),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Metric {
    Load,
    Temperature,
}

impl Metric {
    pub const ALL: [Self; 2] = [Self::Load, Self::Temperature];

    pub const fn label(self, locale: Locale) -> &'static str {
        let texts = &locale.texts().sensors;
        match self {
            Self::Load => texts.metric_load,
            Self::Temperature => texts.metric_temperature,
        }
    }

    fn value(self, value: f64) -> String {
        match self {
            Self::Load => percent(value),
            Self::Temperature => celsius(value),
        }
    }
}

/// A line of the chart: its style (solid for the processor, dashed for the card), its legend word, its stretches
#[derive(Debug, Clone, PartialEq)]
pub struct ChartLine {
    pub class: &'static str,
    pub label: &'static str,
    pub stretches: Vec<Stretch>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SensorChart {
    pub lines: Vec<ChartLine>,
    pub ticks: Vec<Tick>,
    pub times: Vec<TimeLabel>,
    pub points: Vec<Point>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ChartState {
    Loading,
    Error(&'static str),
    Empty(&'static str),
    Ready(SensorChart),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadingRow {
    /// A word of the catalog, or a fan as `LibreHardwareMonitor` names it
    pub label: String,
    pub value: String,
    /// The value is a word for what is missing, drawn muted
    pub is_missing: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadingTable {
    pub title: String,
    pub rows: Vec<ReadingRow>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SensorsReady {
    pub stats: Vec<Stat>,
    pub chart: ChartState,
    pub tables: Vec<ReadingTable>,
    pub has_gpu: bool,
    /// `LibreHardwareMonitor` answered; without it the screen says how to turn the sensors on
    pub has_lhm: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SensorsView {
    Loading,
    Error(&'static str),
    Ready(SensorsReady),
}

pub(crate) fn percent(value: f64) -> String {
    format!("{value:.0} %")
}

pub(crate) fn celsius(value: f64) -> String {
    format!("{value:.0} °C")
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "watts and megahertz are positive and far below u64::MAX, shown whole"
)]
fn whole(value: f64) -> u64 {
    value.max(0.0).round() as u64
}

fn ghz(mhz: f64, locale: Locale) -> String {
    (locale.texts().sensors.ghz)(&format::decimal(mhz / 1000.0, locale))
}

fn mhz(value: f64, locale: Locale) -> String {
    (locale.texts().sensors.mhz)(&format::count(whole(value), locale))
}

fn watts(value: f64, locale: Locale) -> String {
    (locale.texts().sensors.watts)(&format::count(whole(value), locale))
}

/// `nvidia-smi` counts video memory in mebibytes; the panel shows sizes as Explorer does.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "video memory in mebibytes is positive and small"
)]
fn mebibytes(value: f64, locale: Locale) -> String {
    format::bytes((value.max(0.0) * 1024.0 * 1024.0) as u64, locale)
}

fn missing(label: &str, word: &'static str) -> ReadingRow {
    ReadingRow {
        label: label.to_owned(),
        value: word.to_owned(),
        is_missing: true,
    }
}

fn row(label: &str, value: Option<String>, locale: Locale) -> ReadingRow {
    value.map_or_else(
        || missing(label, locale.texts().sensors.not_reported),
        |value| ReadingRow {
            label: label.to_owned(),
            value,
            is_missing: false,
        },
    )
}

/// A value only `LibreHardwareMonitor` gives: without it the row says it is needed.
fn lhm_row(label: &str, value: Option<String>, has_lhm: bool, locale: Locale) -> ReadingRow {
    if has_lhm {
        row(label, value, locale)
    } else {
        missing(label, locale.texts().sensors.needs_lhm)
    }
}

fn pair(used: Option<String>, total: Option<String>, locale: Locale) -> Option<String> {
    let texts = &locale.texts().sensors;
    match (used, total) {
        (Some(used), Some(total)) => Some((texts.of)(&used, &total)),
        (used, _) => used,
    }
}

fn tone_of(temp_c: f64, warm_c: f64, hot_c: f64) -> Tone {
    if temp_c >= hot_c {
        Tone::Danger
    } else if temp_c >= warm_c {
        Tone::Warn
    } else {
        Tone::Ok
    }
}

pub(crate) fn gpu_tone(temp_c: f64) -> Tone {
    tone_of(temp_c, GPU_WARM_C, GPU_HOT_C)
}

pub(crate) fn cpu_tone(temp_c: f64) -> Tone {
    tone_of(temp_c, CPU_WARM_C, CPU_HOT_C)
}

fn memory_text(reading: &SensorReading, locale: Locale) -> Option<String> {
    pair(
        reading
            .ram_used_bytes
            .map(|bytes| format::bytes(bytes, locale)),
        reading
            .ram_total_bytes
            .map(|bytes| format::bytes(bytes, locale)),
        locale,
    )
}

fn power_text(gpu: &GpuReading, locale: Locale) -> Option<String> {
    pair(
        gpu.power_w.map(|value| watts(value, locale)),
        gpu.power_limit_w.map(|value| watts(value, locale)),
        locale,
    )
}

fn vram_text(gpu: &GpuReading, locale: Locale) -> Option<String> {
    pair(
        gpu.vram_used_mb.map(|value| mebibytes(value, locale)),
        gpu.vram_total_mb.map(|value| mebibytes(value, locale)),
        locale,
    )
}

fn stat(label: &'static str, value: Option<String>, hint: Option<String>) -> Stat {
    Stat {
        label: label.to_owned(),
        value: value.unwrap_or_else(|| "—".to_owned()),
        hint,
        tone: None,
    }
}

/// The processor and the card side by side, each with its load and its temperature; the memory is in the table.
fn stats_of(reading: Option<&SensorReading>, locale: Locale) -> Vec<Stat> {
    let texts = &locale.texts().sensors;
    let cpu = reading.map(|reading| &reading.cpu);
    let gpu = reading.and_then(|reading| reading.gpus.first());
    let no_gpu = || Some(texts.no_gpu.to_owned());
    let cpu_temp_hint = if reading.is_some_and(|reading| reading.has_lhm) {
        cpu.and_then(|cpu| cpu.power_w)
            .map(|power| (texts.power_hint)(&watts(power, locale)))
    } else {
        Some(texts.needs_lhm.to_owned())
    };
    vec![
        stat(
            texts.cpu,
            cpu.and_then(|cpu| cpu.load_pct).map(percent),
            cpu.and_then(|cpu| cpu.mhz)
                .map(|value| (texts.clock_hint)(&ghz(value, locale))),
        ),
        Stat {
            tone: cpu.and_then(|cpu| cpu.temp_c).map(cpu_tone),
            ..stat(
                texts.cpu_temperature,
                cpu.and_then(|cpu| cpu.temp_c).map(celsius),
                cpu_temp_hint,
            )
        },
        stat(
            texts.gpu,
            gpu.and_then(|gpu| gpu.load_pct).map(percent),
            gpu.map_or_else(no_gpu, |gpu| {
                vram_text(gpu, locale).map(|vram| (texts.vram_hint)(&vram))
            }),
        ),
        Stat {
            tone: gpu.and_then(|gpu| gpu.temp_c).map(gpu_tone),
            ..stat(
                texts.gpu_temperature,
                gpu.and_then(|gpu| gpu.temp_c).map(celsius),
                gpu.map_or_else(no_gpu, |gpu| {
                    power_text(gpu, locale).map(|power| (texts.power_hint)(&power))
                }),
            )
        },
    ]
}

fn system_table(reading: &SensorReading, locale: Locale) -> ReadingTable {
    let texts = &locale.texts().sensors;
    let cpu = &reading.cpu;
    let has_lhm = reading.has_lhm;
    let clock = cpu.mhz.map(|value| {
        let now = ghz(value, locale);
        cpu.base_mhz.map_or_else(
            || now.clone(),
            |base| (texts.with_base)(&now, &ghz(base, locale)),
        )
    });
    ReadingTable {
        title: texts.system_title.to_owned(),
        rows: vec![
            row(texts.processor, cpu.name.clone(), locale),
            row(texts.load, cpu.load_pct.map(percent), locale),
            row(texts.clock, clock, locale),
            lhm_row(texts.temperature, cpu.temp_c.map(celsius), has_lhm, locale),
            lhm_row(
                texts.power,
                cpu.power_w.map(|value| watts(value, locale)),
                has_lhm,
                locale,
            ),
            row(texts.memory, memory_text(reading, locale), locale),
        ],
    }
}

fn rpm(value: f64, locale: Locale) -> String {
    (locale.texts().sensors.rpm)(&format::count(whole(value), locale))
}

/// The fans `LibreHardwareMonitor` sees, none when it sees none or does not answer.
fn fans_table(fans: &[FanReading], locale: Locale) -> Option<ReadingTable> {
    (!fans.is_empty()).then(|| ReadingTable {
        title: locale.texts().sensors.fans_title.to_owned(),
        rows: fans
            .iter()
            .map(|fan| row(&fan.name, Some(rpm(fan.rpm, locale)), locale))
            .collect(),
    })
}

fn gpu_table(gpu: &GpuReading, locale: Locale) -> ReadingTable {
    let texts = &locale.texts().sensors;
    ReadingTable {
        title: gpu.name.clone(),
        rows: vec![
            row(texts.temperature, gpu.temp_c.map(celsius), locale),
            row(texts.load, gpu.load_pct.map(percent), locale),
            row(texts.power, power_text(gpu, locale), locale),
            row(texts.fan, gpu.fan_pct.map(percent), locale),
            row(
                texts.core_clock,
                gpu.core_mhz.map(|value| mhz(value, locale)),
                locale,
            ),
            row(
                texts.memory_clock,
                gpu.memory_mhz.map(|value| mhz(value, locale)),
                locale,
            ),
            row(texts.vram, vram_text(gpu, locale), locale),
        ],
    }
}

type ValueOf = fn(&SensorPoint) -> Option<f64>;

/// The lines a metric draws; a line without a value in the span (no card) is left out.
fn series_of(
    metric: Metric,
    points: &[&SensorPoint],
    locale: Locale,
) -> Vec<(&'static str, &'static str, ValueOf)> {
    let texts = &locale.texts().sensors;
    let all: Vec<(&'static str, &'static str, ValueOf)> = match metric {
        Metric::Load => vec![
            ("line-cpu", texts.cpu, |point| point.cpu_load_pct),
            ("line-gpu", texts.gpu, |point| point.gpu_load_pct),
        ],
        Metric::Temperature => vec![
            ("line-cpu", texts.cpu, |point| point.cpu_temp_c),
            ("line-gpu", texts.gpu, |point| point.gpu_temp_c),
        ],
    };
    all.into_iter()
        .filter(|(_, _, value_of)| points.iter().any(|point| value_of(point).is_some()))
        .collect()
}

#[allow(
    clippy::cast_precision_loss,
    reason = "seconds within a week are far below f64's exact range"
)]
pub fn sensor_chart(
    points: &[SensorPoint],
    span: Span,
    metric: Metric,
    now: i64,
    locale: Locale,
) -> Option<SensorChart> {
    let span_seconds = span.seconds();
    let from = now - span_seconds;
    let points: Vec<&SensorPoint> = points.iter().filter(|point| point.time >= from).collect();
    let series = series_of(metric, &points, locale);
    if series.is_empty() {
        return None;
    }
    let plot_height = CHART_HEIGHT - BOTTOM - TOP;
    let plot_width = CHART_WIDTH - LEFT;
    let x_of = |time: i64| LEFT + (time - from) as f64 / span_seconds as f64 * plot_width;
    let y_of = |value: f64| TOP + plot_height - value.clamp(0.0, SCALE) / SCALE * plot_height;
    // A gap of three steps breaks a line: the screen was closed, the panel off or the PC asleep
    let break_seconds = span.step() * 3;
    let column = plot_width / (span_seconds as f64 / span.step() as f64);
    let texts = &locale.texts().sensors;
    Some(SensorChart {
        lines: series
            .iter()
            .map(|(class, label, value_of)| ChartLine {
                class,
                label,
                stretches: stretches_of(
                    points.iter().map(|point| (point.time, value_of(point))),
                    break_seconds,
                    &x_of,
                    &y_of,
                ),
            })
            .collect(),
        ticks: [0.0, SCALE / 2.0, SCALE]
            .into_iter()
            .map(|value| Tick {
                y: y_of(value),
                label: metric.value(value),
            })
            .collect(),
        times: (0..=4)
            .map(|step| {
                let time = from + span_seconds / 4 * step;
                TimeLabel {
                    x: x_of(time),
                    label: span.time_label(time, locale),
                }
            })
            .collect(),
        points: points
            .iter()
            .map(|point| {
                let values: Vec<String> = series
                    .iter()
                    .map(|(_, label, value_of)| {
                        let value = value_of(point)
                            .map_or_else(|| "—".to_owned(), |value| metric.value(value));
                        format!("{label} {value}")
                    })
                    .collect();
                Point {
                    x: x_of(point.time) - column / 2.0,
                    width: column,
                    title: (texts.point)(&span.time_label(point.time, locale), &values.join(" · ")),
                }
            })
            .collect(),
    })
}

/// The drawing of a tile's chart: the height of `--size-tile-chart`, with no room for ticks or labels
const TILE_WIDTH: f64 = 240.0;
const TILE_HEIGHT: f64 = 64.0;

/// A metric of the sensors as a tile: its title, the current value, and its history over the span
#[derive(Debug, Clone, PartialEq)]
pub struct SensorTile {
    pub title: &'static str,
    /// The current reading, a dash when only the history has the metric
    pub value: String,
    pub tone: Option<Tone>,
    /// The chart of the span; none when no point of it has the metric
    pub chart: Option<AreaChart>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SensorTiles {
    pub tiles: Vec<SensorTile>,
    /// The fans `LibreHardwareMonitor` sees, as rows: no history exists for them
    pub fans: Option<ReadingTable>,
}

/// What one tile draws and says before the history is read
struct TileSpec {
    title: &'static str,
    /// Names the colour of the chart
    kind: &'static str,
    current: Option<String>,
    tone: Option<Tone>,
    value_of: ValueOf,
    show: fn(f64, Locale) -> String,
    /// The top of the scale: 100 for a percent and for degrees, none when the data sets it
    ceiling: Option<f64>,
}

fn tile_specs(reading: Option<&SensorReading>, locale: Locale) -> Vec<TileSpec> {
    let texts = &locale.texts().sensors;
    let cpu = reading.map(|reading| &reading.cpu);
    let gpu = reading.and_then(|reading| reading.gpus.first());
    let cpu_temp = cpu.and_then(|cpu| cpu.temp_c);
    let gpu_temp = gpu.and_then(|gpu| gpu.temp_c);
    vec![
        TileSpec {
            title: texts.tile_cpu_load,
            kind: "cpu",
            current: cpu.and_then(|cpu| cpu.load_pct).map(percent),
            tone: None,
            value_of: |point| point.cpu_load_pct,
            show: |value, _| percent(value),
            ceiling: Some(SCALE),
        },
        TileSpec {
            title: texts.cpu_temperature,
            kind: "cpu",
            current: cpu_temp.map(celsius),
            tone: cpu_temp.map(cpu_tone),
            value_of: |point| point.cpu_temp_c,
            show: |value, _| celsius(value),
            ceiling: Some(SCALE),
        },
        TileSpec {
            title: texts.tile_cpu_clock,
            kind: "cpu",
            current: cpu.and_then(|cpu| cpu.mhz).map(|value| ghz(value, locale)),
            tone: None,
            value_of: |point| point.cpu_mhz,
            show: ghz,
            ceiling: None,
        },
        TileSpec {
            title: texts.tile_ram,
            kind: "cpu",
            current: reading.and_then(|reading| memory_text(reading, locale)),
            tone: None,
            value_of: |point| point.ram_used_pct,
            show: |value, _| percent(value),
            ceiling: Some(SCALE),
        },
        TileSpec {
            title: texts.gpu_temperature,
            kind: "gpu",
            current: gpu_temp.map(celsius),
            tone: gpu_temp.map(gpu_tone),
            value_of: |point| point.gpu_temp_c,
            show: |value, _| celsius(value),
            ceiling: Some(SCALE),
        },
        TileSpec {
            title: texts.tile_gpu_load,
            kind: "gpu",
            current: gpu.and_then(|gpu| gpu.load_pct).map(percent),
            tone: None,
            value_of: |point| point.gpu_load_pct,
            show: |value, _| percent(value),
            ceiling: Some(SCALE),
        },
        TileSpec {
            title: texts.tile_gpu_power,
            kind: "gpu",
            current: gpu
                .and_then(|gpu| gpu.power_w)
                .map(|value| watts(value, locale)),
            tone: None,
            value_of: |point| point.gpu_power_w,
            show: watts,
            ceiling: None,
        },
    ]
}

/// The chart of one metric over the span, through the one chart builder; none when the span has no value of it.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "seconds within a week are far below f64's exact range; the top of a scale is a small positive count"
)]
fn tile_chart(
    spec: &TileSpec,
    points: &[&SensorPoint],
    span: Span,
    now: i64,
    locale: Locale,
) -> Option<AreaChart> {
    let measured: Vec<(i64, f64)> = points
        .iter()
        .filter_map(|point| (spec.value_of)(point).map(|value| (point.time, value)))
        .collect();
    if measured.is_empty() {
        return None;
    }
    let top = measured
        .iter()
        .map(|(_, value)| *value)
        .fold(0.0_f64, f64::max);
    let y_max = spec
        .ceiling
        .unwrap_or_else(|| f64::from(nice_ceiling(top.ceil() as u32)));
    let texts = &locale.texts().sensors;
    Some(area_chart(ChartInput {
        plot: Plot {
            width: TILE_WIDTH,
            height: TILE_HEIGHT,
            left: 0.0,
            top: 0.0,
            bottom: 0.0,
        },
        x_from: (now - span.seconds()) as f64,
        x_to: now as f64,
        y_max,
        // A gap of three steps breaks a line: the screen was closed, the panel off or the PC asleep
        max_gap: (span.step() * 3) as f64,
        series: vec![SeriesInput {
            kind: spec.kind,
            label: spec.title.to_owned(),
            points: measured
                .iter()
                .map(|(time, value)| (*time as f64, Some(*value)))
                .collect(),
        }],
        ticks: Vec::new(),
        times: Vec::new(),
        hits: measured
            .iter()
            .map(|(time, value)| {
                (
                    *time as f64,
                    (texts.point)(
                        &span.time_label(*time, locale),
                        &(spec.show)(*value, locale),
                    ),
                )
            })
            .collect(),
    }))
}

/// One tile per metric the reading or the span has a value of: a PC without a card has no card tiles, one without
/// `LibreHardwareMonitor` no processor temperature (the screen says how to turn the sensors on).
pub fn sensor_tiles(
    reading: Option<&SensorReading>,
    points: &[SensorPoint],
    span: Span,
    now: i64,
    locale: Locale,
) -> SensorTiles {
    let from = now - span.seconds();
    let points: Vec<&SensorPoint> = points.iter().filter(|point| point.time >= from).collect();
    SensorTiles {
        tiles: tile_specs(reading, locale)
            .into_iter()
            .filter_map(|spec| {
                let chart = tile_chart(&spec, &points, span, now, locale);
                (spec.current.is_some() || chart.is_some()).then(|| SensorTile {
                    title: spec.title,
                    value: spec.current.unwrap_or_else(|| "—".to_owned()),
                    tone: spec.tone,
                    chart,
                })
            })
            .collect(),
        fans: reading.and_then(|reading| fans_table(&reading.fans, locale)),
    }
}

fn chart_state(
    live: &SensorsLive,
    history: Option<Result<&[SensorPoint], &'static str>>,
    span: Span,
    metric: Metric,
    now: i64,
    locale: Locale,
) -> ChartState {
    let texts = &locale.texts().sensors;
    let (points, empty) = if span == Span::Live {
        (live.points.as_slice(), texts.no_points_live)
    } else {
        match history {
            None => return ChartState::Loading,
            Some(Err(message)) => return ChartState::Error(message),
            Some(Ok(points)) => (points, texts.no_points_history),
        }
    };
    sensor_chart(points, span, metric, now, locale)
        .map_or(ChartState::Empty(empty), ChartState::Ready)
}

pub fn sensors_view(
    live: Option<Result<&SensorsLive, &'static str>>,
    history: Option<Result<&[SensorPoint], &'static str>>,
    span: Span,
    metric: Metric,
    now: i64,
    locale: Locale,
) -> SensorsView {
    let live = match live {
        None => return SensorsView::Loading,
        Some(Err(message)) => return SensorsView::Error(message),
        Some(Ok(live)) => live,
    };
    let reading = live.reading.as_ref();
    let mut tables: Vec<ReadingTable> = reading
        .map(|reading| system_table(reading, locale))
        .into_iter()
        .collect();
    tables.extend(
        reading
            .iter()
            .flat_map(|reading| &reading.gpus)
            .map(|gpu| gpu_table(gpu, locale)),
    );
    tables.extend(reading.and_then(|reading| fans_table(&reading.fans, locale)));
    SensorsView::Ready(SensorsReady {
        stats: stats_of(reading, locale),
        chart: chart_state(live, history, span, metric, now, locale),
        tables,
        has_gpu: reading.is_some_and(|reading| !reading.gpus.is_empty()),
        has_lhm: reading.is_some_and(|reading| reading.has_lhm),
    })
}

#[cfg(test)]
mod tests {
    use vitals_ipc::{CpuReading, FanReading};

    use super::*;

    fn card() -> GpuReading {
        GpuReading {
            name: "NVIDIA GeForce RTX 4070 Ti SUPER".to_owned(),
            temp_c: Some(26.72),
            load_pct: Some(20.0),
            power_w: Some(23.54),
            power_limit_w: Some(285.0),
            fan_pct: Some(0.0),
            core_mhz: Some(2805.0),
            memory_mhz: Some(405.0),
            vram_used_mb: Some(1516.0),
            vram_total_mb: Some(16376.0),
        }
    }

    fn reading(gpus: Vec<GpuReading>) -> SensorReading {
        SensorReading {
            time: 1_000,
            cpu: CpuReading {
                name: Some("AMD Ryzen 9 9900X 12-Core Processor".to_owned()),
                load_pct: Some(12.4),
                mhz: Some(4950.0),
                base_mhz: Some(4400.0),
                temp_c: None,
                power_w: None,
            },
            ram_used_bytes: Some(16 * 1024 * 1024 * 1024),
            ram_total_bytes: Some(64 * 1024 * 1024 * 1024),
            gpus,
            fans: Vec::new(),
            has_lhm: false,
        }
    }

    /// The reading with `LibreHardwareMonitor` running: a warm processor and two fans, one of them stopped
    fn with_lhm(reading: SensorReading) -> SensorReading {
        SensorReading {
            cpu: CpuReading {
                temp_c: Some(86.4),
                power_w: Some(141.6),
                ..reading.cpu
            },
            fans: vec![
                FanReading {
                    name: "CPU Fan #1".to_owned(),
                    rpm: 1254.0,
                },
                FanReading {
                    name: "Chassis Fan #1".to_owned(),
                    rpm: 0.0,
                },
            ],
            has_lhm: true,
            ..reading
        }
    }

    fn point(time: i64, cpu: Option<f64>, gpu: Option<f64>) -> SensorPoint {
        SensorPoint {
            time,
            cpu_load_pct: cpu,
            cpu_mhz: None,
            ram_used_pct: None,
            gpu_temp_c: gpu.map(|load| load + 20.0),
            gpu_load_pct: gpu,
            gpu_power_w: None,
            cpu_temp_c: cpu.map(|load| load + 30.0),
        }
    }

    fn live(gpus: Vec<GpuReading>, points: Vec<SensorPoint>) -> SensorsLive {
        SensorsLive {
            reading: Some(reading(gpus)),
            points,
        }
    }

    fn ready(view: SensorsView) -> SensorsReady {
        match view {
            SensorsView::Ready(ready) => ready,
            other => panic!("not ready: {other:?}"),
        }
    }

    #[test]
    fn the_counters_say_the_processor_and_the_card() {
        let answer = live(vec![card()], Vec::new());
        let view = ready(sensors_view(
            Some(Ok(&answer)),
            None,
            Span::Live,
            Metric::Load,
            1_000,
            Locale::En,
        ));
        let values: Vec<&str> = view.stats.iter().map(|stat| stat.value.as_str()).collect();
        assert_eq!(values, ["12 %", "—", "20 %", "27 °C"]);
        assert_eq!(view.stats[0].hint.as_deref(), Some("at 5.0 GHz"));
        // Without LibreHardwareMonitor the processor's temperature says what it needs
        assert_eq!(
            view.stats[1].hint.as_deref(),
            Some(Locale::En.texts().sensors.needs_lhm)
        );
        assert_eq!(view.stats[1].tone, None);
        assert_eq!(view.stats[3].hint.as_deref(), Some("power 24 W of 285 W"));
        assert_eq!(view.stats[3].tone, Some(Tone::Ok));
        assert!(view.has_gpu);
        assert!(!view.has_lhm);
    }

    #[test]
    fn with_lhm_the_processor_has_its_temperature_power_and_fans() {
        let answer = SensorsLive {
            reading: Some(with_lhm(reading(vec![card()]))),
            points: Vec::new(),
        };
        let view = ready(sensors_view(
            Some(Ok(&answer)),
            None,
            Span::Live,
            Metric::Load,
            1_000,
            Locale::En,
        ));
        assert_eq!(view.stats[1].value, "86 °C");
        assert_eq!(view.stats[1].hint.as_deref(), Some("power 142 W"));
        assert_eq!(view.stats[1].tone, Some(Tone::Warn));
        assert!(view.has_lhm);
        let system = &view.tables[0];
        assert_eq!(system.rows[3].value, "86 °C");
        assert_eq!(system.rows[4].value, "142 W");
        let fans = view.tables.last().unwrap();
        assert_eq!(fans.title, Locale::En.texts().sensors.fans_title);
        let rows: Vec<(&str, &str)> = fans
            .rows
            .iter()
            .map(|row| (row.label.as_str(), row.value.as_str()))
            .collect();
        assert_eq!(
            rows,
            [("CPU Fan #1", "1,254 RPM"), ("Chassis Fan #1", "0 RPM")]
        );
        // Running but not reporting the processor: the rows say no data, not what is needed
        let bare = SensorReading {
            cpu: CpuReading {
                temp_c: None,
                power_w: None,
                ..reading(Vec::new()).cpu
            },
            fans: Vec::new(),
            ..with_lhm(reading(Vec::new()))
        };
        let table = system_table(&bare, Locale::En);
        assert_eq!(table.rows[3].value, Locale::En.texts().sensors.not_reported);
        assert_eq!(fans_table(&bare.fans, Locale::En), None);
    }

    #[test]
    fn a_hot_chip_is_marked() {
        assert_eq!(gpu_tone(79.9), Tone::Ok);
        assert_eq!(gpu_tone(80.0), Tone::Warn);
        assert_eq!(gpu_tone(91.0), Tone::Danger);
        assert_eq!(cpu_tone(84.9), Tone::Ok);
        assert_eq!(cpu_tone(85.0), Tone::Warn);
        assert_eq!(cpu_tone(95.0), Tone::Danger);
    }

    #[test]
    fn without_a_card_the_counters_say_so_and_only_the_processor_draws() {
        let answer = live(
            Vec::new(),
            vec![point(400, Some(10.0), None), point(402, Some(30.0), None)],
        );
        let view = ready(sensors_view(
            Some(Ok(&answer)),
            None,
            Span::Live,
            Metric::Load,
            1_000,
            Locale::En,
        ));
        let no_gpu = Locale::En.texts().sensors.no_gpu;
        assert_eq!(view.stats[2].value, "—");
        assert_eq!(view.stats[2].hint.as_deref(), Some(no_gpu));
        assert_eq!(view.stats[3].tone, None);
        assert!(!view.has_gpu);
        assert_eq!(view.tables.len(), 1);
        let ChartState::Ready(chart) = view.chart else {
            panic!("no chart");
        };
        assert_eq!(chart.lines.len(), 1);
        assert_eq!(chart.lines[0].class, "line-cpu");
        // Without a card and without LibreHardwareMonitor there is nothing to draw for the temperature
        let cold = live(
            Vec::new(),
            vec![SensorPoint {
                cpu_temp_c: None,
                ..point(400, Some(10.0), None)
            }],
        );
        let view = ready(sensors_view(
            Some(Ok(&cold)),
            None,
            Span::Live,
            Metric::Temperature,
            1_000,
            Locale::En,
        ));
        assert_eq!(
            view.chart,
            ChartState::Empty(Locale::En.texts().sensors.no_points_live)
        );
    }

    #[test]
    fn the_temperature_draws_the_processor_and_the_card() {
        let points = vec![
            point(400, Some(10.0), Some(5.0)),
            point(402, Some(20.0), None),
        ];
        let chart =
            sensor_chart(&points, Span::Live, Metric::Temperature, 1_000, Locale::En).unwrap();
        let classes: Vec<&str> = chart.lines.iter().map(|line| line.class).collect();
        assert_eq!(classes, ["line-cpu", "line-gpu"]);
        assert!(chart.points[1].title.ends_with("CPU 50 °C · GPU —"));
    }

    #[test]
    fn the_tables_read_the_processor_and_each_card() {
        let answer = live(vec![card()], Vec::new());
        let view = ready(sensors_view(
            Some(Ok(&answer)),
            None,
            Span::Live,
            Metric::Load,
            1_000,
            Locale::Ru,
        ));
        let texts = &Locale::Ru.texts().sensors;
        assert_eq!(view.tables.len(), 2);
        let system = &view.tables[0];
        assert_eq!(system.rows[0].value, "AMD Ryzen 9 9900X 12-Core Processor");
        assert_eq!(
            system.rows[2].value,
            (texts.with_base)(&ghz(4950.0, Locale::Ru), &ghz(4400.0, Locale::Ru))
        );
        assert!(system.rows[3].is_missing);
        assert_eq!(system.rows[3].value, texts.needs_lhm);
        assert_eq!(system.rows[4].value, texts.needs_lhm);
        let gpu = &view.tables[1];
        assert_eq!(gpu.title, "NVIDIA GeForce RTX 4070 Ti SUPER");
        assert_eq!(gpu.rows[4].value, (texts.mhz)("2\u{a0}805"));
        let bare = GpuReading {
            fan_pct: None,
            ..card()
        };
        assert!(gpu_table(&bare, Locale::Ru).rows[3].is_missing);
    }

    #[test]
    fn the_live_chart_breaks_where_the_screen_was_closed() {
        let points = vec![
            point(400, Some(10.0), Some(5.0)),
            point(402, Some(20.0), Some(6.0)),
            // Closed for a minute
            point(470, Some(30.0), Some(7.0)),
            point(472, Some(40.0), None),
        ];
        let chart = sensor_chart(&points, Span::Live, Metric::Load, 1_000, Locale::En).unwrap();
        let cpu = &chart.lines[0].stretches;
        assert_eq!(cpu.len(), 2);
        assert!(matches!(cpu[0], Stretch::Line(_)));
        // The card's last value is missing: its second stretch is one point
        assert!(matches!(chart.lines[1].stretches[1], Stretch::Dot { .. }));
        assert_eq!(chart.points.len(), 4);
        assert!(chart.points[3].title.ends_with("CPU 40 % · GPU —"));
        assert_eq!(chart.ticks[2].label, "100 %");
    }

    #[test]
    fn the_history_waits_fails_or_draws_on_its_own() {
        let answer = live(vec![card()], Vec::new());
        let at = |history| {
            ready(sensors_view(
                Some(Ok(&answer)),
                history,
                Span::Day,
                Metric::Temperature,
                100_000,
                Locale::En,
            ))
            .chart
        };
        assert_eq!(at(None), ChartState::Loading);
        assert_eq!(at(Some(Err("storage"))), ChartState::Error("storage"));
        assert_eq!(
            at(Some(Ok(&[]))),
            ChartState::Empty(Locale::En.texts().sensors.no_points_history)
        );
        let history = [point(99_000, Some(5.0), Some(20.0))];
        let ChartState::Ready(chart) = at(Some(Ok(&history))) else {
            panic!("no chart");
        };
        assert_eq!(chart.ticks[1].label, "50 °C");
    }

    #[test]
    fn the_screen_waits_for_its_first_answer() {
        assert_eq!(
            sensors_view(None, None, Span::Live, Metric::Load, 0, Locale::En),
            SensorsView::Loading
        );
        assert_eq!(
            sensors_view(
                Some(Err("timeout")),
                None,
                Span::Live,
                Metric::Load,
                0,
                Locale::En
            ),
            SensorsView::Error("timeout")
        );
    }

    fn titles(tiles: &SensorTiles) -> Vec<&'static str> {
        tiles.tiles.iter().map(|tile| tile.title).collect()
    }

    fn tile_point(time: i64, load: f64) -> SensorPoint {
        SensorPoint {
            cpu_mhz: Some(load * 50.0),
            ram_used_pct: Some(load),
            gpu_power_w: Some(load),
            ..point(time, Some(load), Some(load))
        }
    }

    #[test]
    fn a_pc_with_a_card_and_the_sensors_has_a_tile_for_each_metric() {
        let reading = with_lhm(reading(vec![card()]));
        let points = [tile_point(400, 10.0), tile_point(402, 30.0)];
        let tiles = sensor_tiles(Some(&reading), &points, Span::Live, 1_000, Locale::En);
        assert_eq!(
            titles(&tiles),
            [
                "CPU load",
                "CPU temperature",
                "CPU clock",
                "Memory",
                "GPU temperature",
                "GPU load",
                "GPU power"
            ]
        );
        let values: Vec<&str> = tiles.tiles.iter().map(|tile| tile.value.as_str()).collect();
        assert_eq!(
            values,
            [
                "12 %",
                "86 °C",
                "5.0 GHz",
                "16.0 GB of 64.0 GB",
                "27 °C",
                "20 %",
                "24 W"
            ]
        );
        assert_eq!(tiles.tiles[1].tone, Some(Tone::Warn));
        assert_eq!(tiles.tiles[4].tone, Some(Tone::Ok));
        assert_eq!(tiles.tiles[0].tone, None);
        assert!(tiles.tiles.iter().all(|tile| tile.chart.is_some()));
        let fans = tiles.fans.expect("the fans tile");
        assert_eq!(fans.rows.len(), 2);
    }

    #[test]
    fn a_pc_without_a_card_has_no_card_tiles() {
        let reading = reading(Vec::new());
        let points = [400, 402].map(|time| SensorPoint {
            cpu_temp_c: None,
            ..point(time, Some(10.0), None)
        });
        let tiles = sensor_tiles(Some(&reading), &points, Span::Live, 1_000, Locale::En);
        // No LibreHardwareMonitor either: the processor's temperature and the fans are not there
        assert_eq!(titles(&tiles), ["CPU load", "CPU clock", "Memory"]);
        assert_eq!(tiles.fans, None);
        // The memory has a reading but no point yet: a value without a chart
        assert_eq!(tiles.tiles[2].chart, None);
        assert!(tiles.tiles[0].chart.is_some());
    }

    #[test]
    fn a_metric_only_the_history_has_is_a_tile_with_a_dash() {
        let points = [tile_point(400, 10.0)];
        let tiles = sensor_tiles(None, &points, Span::Live, 1_000, Locale::Ru);
        assert_eq!(tiles.tiles.len(), 7);
        assert_eq!(tiles.tiles[0].title, "Нагрузка процессора");
        assert!(tiles.tiles.iter().all(|tile| tile.value == "—"));
        assert_eq!(tiles.tiles[1].tone, None);
        let nothing = sensor_tiles(None, &[], Span::Live, 1_000, Locale::En);
        assert_eq!(nothing.tiles, []);
        // A point older than the span is not drawn
        let old = [tile_point(100, 10.0)];
        assert_eq!(
            sensor_tiles(None, &old, Span::Live, 1_000, Locale::En).tiles,
            []
        );
    }

    #[test]
    fn a_tile_chart_scales_into_the_tile_plot_and_breaks_where_the_screen_was_closed() {
        let points = [
            tile_point(400, 10.0),
            tile_point(402, 30.0),
            // Closed for a minute
            tile_point(470, 30.0),
        ];
        let tiles = sensor_tiles(None, &points, Span::Live, 1_000, Locale::En);
        let chart = tiles.tiles[0].chart.as_ref().expect("a chart");
        assert_eq!(chart.ticks, []);
        assert_eq!(chart.times, []);
        assert_eq!(chart.hits.len(), 3);
        assert!(chart.hits[1].title.ends_with("30 %"));
        let stretches = &chart.series[0].stretches;
        assert_eq!(stretches.len(), 2);
        assert_eq!(stretches[0].len(), 2);
        assert_eq!(stretches[1].len(), 1);
        // 10 % of 0..100 on a plot 64 high: 90 % of the way down is 57.6
        let (x, y) = stretches[0][0];
        assert!(x.abs() < 1e-9);
        assert!((y - 57.6).abs() < 1e-9);
        assert_eq!(chart.series[0].kind, "cpu");
        assert_eq!(tiles.tiles[5].chart.as_ref().unwrap().series[0].kind, "gpu");
    }

    #[test]
    fn the_clock_and_the_power_set_their_own_scale() {
        let points = [tile_point(400, 99.0)];
        let tiles = sensor_tiles(None, &points, Span::Live, 1_000, Locale::En);
        // 4950 MHz on a scale up to 5000, 99 W on a scale up to 100
        let clock = tiles.tiles[2].chart.as_ref().unwrap();
        assert!((clock.series[0].stretches[0][0].1 - 0.64).abs() < 1e-9);
        let power = tiles.tiles[6].chart.as_ref().unwrap();
        assert!((power.series[0].stretches[0][0].1 - 0.64).abs() < 1e-9);
    }
}
