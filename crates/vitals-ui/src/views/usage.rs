//! What takes the system drive as data: the bar, its parts out of [`BAR_WIDTH`], and the legend that names them.

use vitals_ipc::{DiskUsage, DisksPart, SystemVolume};

use crate::format;
use crate::i18n::Locale;

/// The width of the drawing: the parts and the gaps between them fill it
pub const BAR_WIDTH: u32 = 1000;
const GAP: u32 = 2;
/// A share above zero is at least this wide
const MIN_WIDTH: u32 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Share {
    System,
    Code,
    Files,
    Reclaim,
    /// All the used space, where no scan shares it out
    Used,
    Free,
}

impl Share {
    pub const fn code(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Code => "code",
            Self::Files => "files",
            Self::Reclaim => "reclaim",
            Self::Used => "used",
            Self::Free => "free",
        }
    }

    const fn word(self, locale: Locale) -> &'static str {
        let texts = &locale.texts().usage;
        match self {
            Self::System => texts.system,
            Self::Code => texts.code,
            Self::Files => texts.files,
            Self::Reclaim => texts.reclaim,
            Self::Used => texts.used,
            Self::Free => texts.free,
        }
    }
}

/// A rectangle of the bar
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BarPart {
    pub share: Share,
    pub x: u32,
    pub width: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegendRow {
    pub share: Share,
    pub word: &'static str,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageView {
    pub title: String,
    pub bar: Vec<BarPart>,
    /// The parts of the bar, and the free space even when there is none
    pub legend: Vec<LegendRow>,
    /// The day of the scan; `None` without one
    pub scanned: Option<String>,
    /// Without a saved scan: how to get the shares
    pub hint: Option<&'static str>,
    /// The title and the numbers of the legend, for the drawing
    pub label: String,
}

/// The bar of the system drive; `None` when the drive was not found.
pub fn usage_view(part: &DisksPart, locale: Locale) -> Option<UsageView> {
    let volume = part.volume.as_ref()?;
    let texts = &locale.texts().usage;
    let shares = shares_of(volume, part.usage.as_ref());
    let is_upper_bound = part.usage.is_some_and(|usage| usage.is_upper_bound);
    let title = (texts.title)(&volume.letter, &format::bytes(volume.total_bytes, locale));
    let legend: Vec<LegendRow> = shares
        .iter()
        .filter(|(share, bytes)| *bytes > 0 || *share == Share::Free)
        .map(|&(share, bytes)| {
            let size = format::bytes(bytes, locale);
            LegendRow {
                share,
                word: share.word(locale),
                value: if share == Share::Reclaim && is_upper_bound {
                    (texts.up_to)(&size)
                } else {
                    size
                },
            }
        })
        .collect();
    let numbers: Vec<String> = legend
        .iter()
        .map(|row| format!("{} {}", row.word, row.value))
        .collect();
    Some(UsageView {
        label: format!("{title}: {}", numbers.join(", ")),
        title,
        bar: bar_of(&shares),
        legend,
        scanned: part
            .usage
            .and_then(|usage| format::local_time(usage.scanned_at))
            .map(|time| (texts.scanned)(&format::date(time.date(), locale))),
        hint: part.usage.is_none().then_some(texts.scan_hint),
    })
}

/// The shares of the drive in the order of the bar.
fn shares_of(volume: &SystemVolume, usage: Option<&DiskUsage>) -> Vec<(Share, u64)> {
    let free = (Share::Free, volume.free_bytes);
    match usage {
        Some(usage) => vec![
            (Share::System, usage.system_bytes),
            (Share::Code, usage.code_bytes),
            (Share::Files, usage.files_bytes),
            (Share::Reclaim, usage.reclaim_bytes),
            free,
        ],
        None => vec![
            (
                Share::Used,
                volume.total_bytes.saturating_sub(volume.free_bytes),
            ),
            free,
        ],
    }
}

/// The parts above zero, left to right with a gap between them, in proportion to their bytes. A part under the least
/// width is raised to it, and the widest one gives up the difference.
fn bar_of(shares: &[(Share, u64)]) -> Vec<BarPart> {
    let shown: Vec<(Share, u64)> = shares
        .iter()
        .copied()
        .filter(|(_, bytes)| *bytes > 0)
        .collect();
    let total: u128 = shown.iter().map(|(_, bytes)| u128::from(*bytes)).sum();
    if total == 0 {
        return Vec::new();
    }
    let gaps = u32::try_from(shown.len().saturating_sub(1)).unwrap_or_default();
    let room = BAR_WIDTH.saturating_sub(GAP * gaps);

    // The ends are rounded, not the widths, so the widths add up to the room
    let mut seen = 0_u128;
    let mut start = 0;
    let mut widths: Vec<u32> = shown
        .iter()
        .map(|(_, bytes)| {
            seen += u128::from(*bytes);
            let end = u32::try_from(seen * u128::from(room) / total).unwrap_or(room);
            let width = end - start;
            start = end;
            width
        })
        .collect();

    let mut excess = 0;
    for width in &mut widths {
        if *width < MIN_WIDTH {
            excess += MIN_WIDTH - *width;
            *width = MIN_WIDTH;
        }
    }
    if let Some(widest) = widths.iter_mut().max() {
        *widest = widest.saturating_sub(excess);
    }

    let mut x = 0;
    shown
        .into_iter()
        .zip(widths)
        .map(|((share, _), width)| {
            let part = BarPart { share, x, width };
            x += width + GAP;
            part
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOCALES: [Locale; 2] = [Locale::Ru, Locale::En];
    const GIB: u64 = 1024 * 1024 * 1024;
    /// 2026-12-27 12:00 UTC
    const SCANNED_AT: i64 = 1_798_372_800;

    /// The volume of the example of Acceptance: 500 with 40 free
    fn part(usage: Option<DiskUsage>) -> DisksPart {
        DisksPart {
            volume: Some(SystemVolume {
                letter: "C".to_owned(),
                free_bytes: 40 * GIB,
                total_bytes: 500 * GIB,
                used_pct: 92,
            }),
            tone: None,
            is_low: false,
            usage,
        }
    }

    fn usage(system: u64, code: u64, files: u64, reclaim: u64) -> DiskUsage {
        DiskUsage {
            system_bytes: system,
            code_bytes: code,
            files_bytes: files,
            reclaim_bytes: reclaim,
            is_upper_bound: true,
            scanned_at: SCANNED_AT,
        }
    }

    fn example() -> DiskUsage {
        usage(199 * GIB, 160 * GIB, 80 * GIB, 21 * GIB)
    }

    fn view(usage: Option<DiskUsage>, locale: Locale) -> UsageView {
        usage_view(&part(usage), locale).unwrap()
    }

    fn geometry(view: &UsageView) -> Vec<(Share, u32, u32)> {
        view.bar
            .iter()
            .map(|part| (part.share, part.x, part.width))
            .collect()
    }

    fn rows(view: &UsageView) -> Vec<(Share, &str, &str)> {
        view.legend
            .iter()
            .map(|row| (row.share, row.word, row.value.as_str()))
            .collect()
    }

    #[test]
    fn usage_bar_shares_1000_with_gaps_of_2() {
        let view = view(Some(example()), Locale::En);
        assert_eq!(
            geometry(&view),
            [
                (Share::System, 0, 394),
                (Share::Code, 396, 318),
                (Share::Files, 716, 158),
                (Share::Reclaim, 876, 42),
                (Share::Free, 920, 80),
            ]
        );
    }

    #[test]
    fn usage_legend_names_each_share_and_its_size() {
        for locale in LOCALES {
            let texts = &locale.texts().usage;
            let view = view(Some(example()), locale);
            let size = |gib: u64| format::bytes(gib * GIB, locale);
            let (system, code, files, free) = (size(199), size(160), size(80), size(40));
            let reclaim = (texts.up_to)(&size(21));
            assert_eq!(
                rows(&view),
                [
                    (Share::System, texts.system, system.as_str()),
                    (Share::Code, texts.code, code.as_str()),
                    (Share::Files, texts.files, files.as_str()),
                    (Share::Reclaim, texts.reclaim, reclaim.as_str()),
                    (Share::Free, texts.free, free.as_str()),
                ]
            );
            assert_eq!(view.title, (texts.title)("C", &size(500)));
            assert!(view.label.starts_with(&view.title));
            assert!(view.label.contains(&format!("{} {reclaim}", texts.reclaim)));
            assert_eq!(view.hint, None);
        }
    }

    #[test]
    fn usage_says_up_to_only_of_an_upper_bound() {
        for locale in LOCALES {
            let exact = DiskUsage {
                is_upper_bound: false,
                ..example()
            };
            let view = view(Some(exact), locale);
            assert_eq!(view.legend[3].value, format::bytes(21 * GIB, locale));
        }
    }

    #[test]
    fn usage_gives_the_day_of_the_scan() {
        for locale in LOCALES {
            let day = format::local_time(SCANNED_AT).unwrap().date();
            assert_eq!(
                view(Some(example()), locale).scanned,
                Some((locale.texts().usage.scanned)(&format::date(day, locale)))
            );
        }
    }

    #[test]
    fn usage_leaves_a_share_of_zero_out() {
        let view = view(Some(usage(260 * GIB, 200 * GIB, 0, 0)), Locale::En);
        let shown = [Share::System, Share::Code, Share::Free];
        assert_eq!(
            view.bar.iter().map(|part| part.share).collect::<Vec<_>>(),
            shown
        );
        assert_eq!(
            view.legend.iter().map(|row| row.share).collect::<Vec<_>>(),
            shown
        );
        let last = view.bar.last().unwrap();
        assert_eq!(last.x + last.width, BAR_WIDTH);
    }

    #[test]
    fn usage_widens_a_thin_share_at_the_cost_of_the_widest() {
        let thin = usage(459 * GIB, 1, GIB, 0);
        let view = view(Some(thin), Locale::En);
        // Of 994 for four parts: the code of one byte rounds to 0 and the files to 2; both get 4, the system gives the 6
        assert_eq!(
            geometry(&view),
            [
                (Share::System, 0, 906),
                (Share::Code, 908, 4),
                (Share::Files, 914, 4),
                (Share::Free, 920, 80),
            ]
        );
    }

    #[test]
    fn usage_of_a_full_drive_still_names_the_free_space() {
        let mut full = part(Some(usage(500 * GIB, 0, 0, 0)));
        full.volume = full.volume.map(|volume| SystemVolume {
            free_bytes: 0,
            ..volume
        });
        let view = usage_view(&full, Locale::En).unwrap();
        assert_eq!(geometry(&view), [(Share::System, 0, BAR_WIDTH)]);
        assert_eq!(view.legend[1].share, Share::Free);
        assert_eq!(view.legend[1].value, format::bytes(0, Locale::En));
    }

    #[test]
    fn usage_without_a_scan_is_used_and_free_with_the_hint() {
        for locale in LOCALES {
            let texts = &locale.texts().usage;
            let view = view(None, locale);
            let (used, free) = (
                format::bytes(460 * GIB, locale),
                format::bytes(40 * GIB, locale),
            );
            assert_eq!(
                rows(&view),
                [
                    (Share::Used, texts.used, used.as_str()),
                    (Share::Free, texts.free, free.as_str()),
                ]
            );
            assert_eq!(
                geometry(&view),
                [(Share::Used, 0, 918), (Share::Free, 920, 80)]
            );
            assert_eq!(view.hint, Some(texts.scan_hint));
            assert_eq!(view.scanned, None);
        }
    }

    #[test]
    fn usage_without_a_volume_is_none() {
        for locale in LOCALES {
            let lost = DisksPart {
                volume: None,
                ..part(Some(example()))
            };
            assert_eq!(usage_view(&lost, locale), None);
        }
    }
}
