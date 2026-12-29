//! The volumes and the drives: the volume rows and the drive rows.

use vitals_ipc::{DiskHealth, DisksOverview, PhysicalDisk, Volume};

use super::Tone;
use crate::format;
use crate::i18n::Locale;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VolumeRow {
    pub name: String,
    /// The used and the whole size in words
    pub used_of: String,
    pub used_percent: u8,
    /// The used share in words: the state is never the bar alone
    pub share: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveRow {
    pub name: String,
    pub health_tone: Tone,
    pub health: &'static str,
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
    VolumeRow {
        name: if volume.label.is_empty() {
            format!("{}:", volume.letter)
        } else {
            format!("{}: {}", volume.letter, volume.label)
        },
        used_of: (texts.used_of)(
            &format::bytes(used, locale),
            &format::bytes(volume.total_bytes, locale),
        ),
        used_percent,
        share: (texts.ring_share)(used_percent),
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

fn drive_row(drive: &PhysicalDisk, locale: Locale) -> DriveRow {
    let texts = &locale.texts().disks;
    let (health_tone, health) = match drive.health {
        DiskHealth::Healthy => (Tone::Ok, texts.healthy),
        DiskHealth::Warning => (Tone::Warn, texts.warning),
        DiskHealth::Unhealthy => (Tone::Danger, texts.unhealthy),
        DiskHealth::Unknown => (Tone::Accent, texts.unknown),
    };
    DriveRow {
        name: format!(
            "{} · {} · {}",
            drive.name,
            drive.media,
            format::bytes(drive.size_bytes, locale)
        ),
        health_tone,
        health,
        counters: counters_line(drive, locale),
    }
}

/// The rows of the volumes and of the drives, in the order of the answer; what Windows did not answer is an empty list.
pub fn hardware_rows(overview: &DisksOverview, locale: Locale) -> (Vec<VolumeRow>, Vec<DriveRow>) {
    let volumes = overview
        .volumes
        .iter()
        .map(|volume| volume_row(volume, locale))
        .collect();
    let drives = overview
        .physical_disks
        .iter()
        .map(|drive| drive_row(drive, locale))
        .collect();
    (volumes, drives)
}

#[cfg(test)]
mod tests {
    use super::*;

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
        drive_row(drive, locale).counters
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
        assert_eq!(drive_row(&all, Locale::En).health, "healthy");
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

    fn answered(volumes: Vec<Volume>, physical_disks: Vec<PhysicalDisk>) -> DisksOverview {
        DisksOverview {
            volumes,
            physical_disks,
            scan: None,
        }
    }

    #[test]
    fn an_empty_answer_gives_two_empty_lists() {
        let rows = hardware_rows(&answered(vec![], vec![]), Locale::En);
        assert_eq!(rows, (vec![], vec![]));
    }

    #[test]
    fn each_volume_and_each_drive_of_the_answer_has_its_row() {
        let volume = |letter: &str, label: &str| Volume {
            letter: letter.to_owned(),
            label: label.to_owned(),
            total_bytes: 1000 * GIB,
            free_bytes: 300 * GIB,
        };
        let failing = PhysicalDisk {
            health: DiskHealth::Unhealthy,
            ..drive(None, None, None)
        };
        let overview = answered(
            vec![volume("C", ""), volume("D", "Data")],
            vec![failing.clone()],
        );
        let (volumes, drives) = hardware_rows(&overview, Locale::En);
        let names: Vec<&str> = volumes.iter().map(|row| row.name.as_str()).collect();
        assert_eq!(names, ["C:", "D: Data"]);
        assert_eq!(volumes[0].used_percent, 70);
        assert_eq!(volumes[0].share, "70 %");
        assert_eq!(drives, [drive_row(&failing, Locale::En)]);
        assert_eq!(drives[0].name, "Disk · SSD · 500.0 GB");
        assert_eq!(drives[0].health_tone, Tone::Danger);
    }
}
