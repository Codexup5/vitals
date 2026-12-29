//! The volumes and the drives: the rings, the volume rows and the drive rows.

use vitals_ipc::{DiskHealth, PhysicalDisk, Volume};

use super::Tone;
use crate::format;
use crate::i18n::Locale;

/// The radius of a ring in its 100 by 100 view box
pub const RING_RADIUS: f64 = 42.0;
/// The length of the whole circle of a ring: 2 pi r
pub const RING_CIRCUMFERENCE: f64 = std::f64::consts::TAU * RING_RADIUS;

/// The geometry of a ring: a circle of `RING_RADIUS` whose filled arc starts at 12 o'clock (`stroke-dasharray` is
/// "arc circumference")
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ring {
    pub arc: f64,
    pub circumference: f64,
}

/// The ring of a volume used by this share: 0 is an empty circle, 100 a full one
pub fn ring_of(used_percent: u8) -> Ring {
    Ring {
        arc: f64::from(used_percent.min(100)) / 100.0 * RING_CIRCUMFERENCE,
        circumference: RING_CIRCUMFERENCE,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct VolumeRow {
    pub letter: String,
    pub name: String,
    pub used: String,
    /// The used and the whole size in words
    pub used_of: String,
    pub free: String,
    pub used_percent: u8,
    pub ring: Ring,
    /// The words in the centre of the ring: the state is never colour alone
    pub share: String,
    /// What a screen reader says of the whole ring
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveRow {
    pub key: String,
    pub name: String,
    pub health_tone: Tone,
    pub health: &'static str,
    pub temperature: String,
    pub wear: String,
    pub hours: String,
    /// The counters Windows reports, in one line, or the sentence that it reports none
    pub counters: String,
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "a share of a volume rounds to 0..=100"
)]
fn percent(part: u64, whole: u64) -> u8 {
    if whole == 0 {
        0
    } else {
        (part as f64 / whole as f64 * 100.0)
            .round()
            .clamp(0.0, 100.0) as u8
    }
}

pub(super) fn volume_row(volume: &Volume, locale: Locale) -> VolumeRow {
    let texts = &locale.texts().disks;
    let used = volume.total_bytes.saturating_sub(volume.free_bytes);
    let used_percent = percent(used, volume.total_bytes);
    let name = if volume.label.is_empty() {
        format!("{}:", volume.letter)
    } else {
        format!("{}: {}", volume.letter, volume.label)
    };
    VolumeRow {
        letter: volume.letter.clone(),
        label: (texts.ring_label)(&name, used_percent),
        share: (texts.ring_share)(used_percent),
        ring: ring_of(used_percent),
        name,
        used: (texts.volume_used)(
            &format::bytes(used, locale),
            &format::bytes(volume.total_bytes, locale),
        ),
        used_of: (texts.used_of)(
            &format::bytes(used, locale),
            &format::bytes(volume.total_bytes, locale),
        ),
        free: (texts.volume_free)(&format::bytes(volume.free_bytes, locale)),
        used_percent,
    }
}

fn counters_line(drive: &PhysicalDisk, locale: Locale) -> String {
    let texts = &locale.texts().disks;
    let counters: Vec<String> = [
        drive.temperature_c.map(texts.temperature),
        drive.wear_percent.map(texts.worn),
        drive
            .power_on_hours
            .map(|hours| (texts.in_use)(&format::count(hours, locale))),
    ]
    .into_iter()
    .flatten()
    .collect();
    if counters.is_empty() {
        texts.no_counters.to_owned()
    } else {
        counters.join(", ")
    }
}

pub(super) fn drive_row(index: usize, drive: &PhysicalDisk, locale: Locale) -> DriveRow {
    let texts = &locale.texts().disks;
    let missing = locale.texts().common.missing;
    let (health_tone, health) = match drive.health {
        DiskHealth::Healthy => (Tone::Ok, texts.healthy),
        DiskHealth::Warning => (Tone::Warn, texts.warning),
        DiskHealth::Unhealthy => (Tone::Danger, texts.unhealthy),
        DiskHealth::Unknown => (Tone::Accent, texts.unknown),
    };
    DriveRow {
        key: format!("{}-{index}", drive.name),
        name: format!(
            "{} · {} · {}",
            drive.name,
            drive.media,
            format::bytes(drive.size_bytes, locale)
        ),
        health_tone,
        health,
        temperature: drive
            .temperature_c
            .map_or_else(|| missing.to_owned(), |value| format!("{value} °C")),
        wear: drive
            .wear_percent
            .map_or_else(|| missing.to_owned(), |value| format!("{value} %")),
        hours: drive.power_on_hours.map_or_else(
            || missing.to_owned(),
            |value| (texts.hours_value)(&format::count(value, locale)),
        ),
        counters: counters_line(drive, locale),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ring_fills_its_share_of_the_circle_from_twelve_oclock() {
        let close = |left: f64, right: f64| (left - right).abs() < 1e-3;
        assert!(close(ring_of(0).arc, 0.0));
        assert!(close(ring_of(50).arc, 131.947));
        assert!(close(ring_of(100).arc, 263.894));
        assert!(close(ring_of(50).circumference, 263.894));
        assert!(close(ring_of(200).arc, 263.894));
    }

    const GIB: u64 = 1024 * 1024 * 1024;

    fn drive(temperature: Option<u32>, wear: Option<u32>, hours: Option<u64>) -> PhysicalDisk {
        PhysicalDisk {
            name: "Disk".to_owned(),
            media: "SSD".to_owned(),
            size_bytes: 500 * GIB,
            health: DiskHealth::Healthy,
            temperature_c: temperature,
            wear_percent: wear,
            power_on_hours: hours,
        }
    }

    fn counters(drive: &PhysicalDisk, locale: Locale) -> String {
        drive_row(0, drive, locale).counters
    }

    #[test]
    fn the_counters_of_a_drive_stand_in_one_line() {
        let all = drive(Some(41), Some(3), Some(12_345));
        assert_eq!(
            counters(&all, Locale::En),
            "41 °C, 3 % worn, 12,345 h in use"
        );
        let hours = format::count(12_345, Locale::Ru);
        assert_eq!(
            counters(&all, Locale::Ru),
            format!("41 °C, износ 3 %, в работе {hours} ч")
        );
        assert_eq!(drive_row(0, &all, Locale::En).health, "healthy");
    }

    #[test]
    fn a_counter_windows_does_not_report_is_left_out() {
        let no_wear = drive(Some(41), None, Some(7));
        assert_eq!(counters(&no_wear, Locale::En), "41 °C, 7 h in use");
        let none = drive(None, None, None);
        assert_eq!(
            counters(&none, Locale::En),
            "Windows reports no counters for this drive."
        );
    }

    #[test]
    fn a_volume_says_how_much_of_it_is_used() {
        let row = |total_bytes, free_bytes| {
            let volume = Volume {
                letter: "C".to_owned(),
                label: String::new(),
                total_bytes,
                free_bytes,
            };
            let row = volume_row(&volume, Locale::En);
            (row.used_of, row.used_percent)
        };
        let said = |words: &str, percent| (words.to_owned(), percent);
        assert_eq!(row(500 * GIB, 0), said("500.0 GB of 500.0 GB used", 100));
        assert_eq!(
            row(500 * GIB, 500 * GIB),
            said("0.0 MB of 500.0 GB used", 0)
        );
        assert_eq!(row(0, 0), said("0.0 MB of 0.0 MB used", 0));
    }
}
