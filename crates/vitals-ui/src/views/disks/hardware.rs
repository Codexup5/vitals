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
        free: (texts.volume_free)(&format::bytes(volume.free_bytes, locale)),
        used_percent,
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
}
