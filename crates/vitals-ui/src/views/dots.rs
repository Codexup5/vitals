//! The dot chart of the last two hours as data: a column of 8 squares per five-minute slot, lit from the bottom, the
//! lit ones and the off ones as two paths, and the label that says the numbers.

use std::fmt::Write;

use vitals_ipc::Trend;

const ROWS: u32 = 8;
/// The side of a cell; its square is 8 by 8 with a corner radius of 2, one unit in from each edge
const CELL: usize = 10;

/// The words of the label, given by the screen
#[derive(Debug, Clone, Copy)]
pub struct DotsTexts<'a> {
    /// What is drawn and over what span
    pub title: &'a str,
    pub lowest: &'a str,
    pub highest: &'a str,
    pub now: &'a str,
    pub no_readings: &'a str,
    /// Stands after each number
    pub unit: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DotsView {
    pub width: usize,
    pub height: usize,
    /// The `d` of the lit squares
    pub lit: String,
    /// The `d` of the other squares of the columns that have a reading
    pub off: String,
    pub label: String,
}

/// The chart of a trend whose full column is `top`. A reading lights at least one row and at most all of them; an empty
/// slot has no squares at all.
pub fn dots_of(trend: &Trend, top: f64, texts: DotsTexts<'_>) -> DotsView {
    let mut lit = String::new();
    let mut off = String::new();
    for (column, slot) in trend.slots.iter().enumerate() {
        let Some(value) = slot else {
            continue;
        };
        let rows = (value / top * f64::from(ROWS))
            .round()
            .clamp(1.0, f64::from(ROWS));
        let mut y = 1;
        for level in (1..=ROWS).rev() {
            let path = if f64::from(level) <= rows {
                &mut lit
            } else {
                &mut off
            };
            push_square(path, column * CELL + 1, y);
            y += CELL;
        }
    }
    DotsView {
        width: trend.slots.len() * CELL,
        height: ROWS as usize * CELL,
        lit,
        off,
        label: label_of(&trend.slots, texts),
    }
}

fn push_square(path: &mut String, x: usize, y: usize) {
    let start = x + 2;
    let _ = write!(
        path,
        "M{start} {y}h4a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2h-4a2 2 0 0 1-2-2v-4a2 2 0 0 1 2-2z"
    );
}

/// The lowest, the highest and the newest reading. "Now" is left out when the newest slot is empty: an older reading
/// is not the present one.
fn label_of(slots: &[Option<f64>], texts: DotsTexts<'_>) -> String {
    let DotsTexts {
        title,
        lowest,
        highest,
        now,
        no_readings,
        unit,
    } = texts;
    let readings = || slots.iter().flatten().copied();
    let (Some(low), Some(high)) = (readings().reduce(f64::min), readings().reduce(f64::max)) else {
        return format!("{title}: {no_readings}");
    };
    let mut label = format!("{title}: {lowest} {low:.0} {unit}, {highest} {high:.0} {unit}");
    if let Some(value) = slots.last().copied().flatten() {
        let _ = write!(label, ", {now} {value:.0} {unit}");
    }
    label
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXTS: DotsTexts<'static> = DotsTexts {
        title: "CPU for 2 hours",
        lowest: "lowest",
        highest: "highest",
        now: "now",
        no_readings: "no readings",
        unit: "°C",
    };

    fn view(slots: Vec<Option<f64>>) -> DotsView {
        dots_of(&Trend { slots }, 85.0, TEXTS)
    }

    fn squares(path: &str) -> usize {
        path.matches('M').count()
    }

    /// The `x y` each square of a path starts at
    fn starts(path: &str) -> Vec<&str> {
        path.split('M')
            .skip(1)
            .filter_map(|square| square.split('h').next())
            .collect()
    }

    #[test]
    fn dots_light_from_the_bottom() {
        let dots = view(vec![Some(43.0)]);
        assert_eq!(starts(&dots.lit), ["3 41", "3 51", "3 61", "3 71"]);
        assert_eq!(starts(&dots.off), ["3 1", "3 11", "3 21", "3 31"]);
    }

    #[test]
    fn a_square_is_8_by_8_with_round_corners() {
        let dots = view(vec![Some(0.0)]);
        assert_eq!(
            dots.lit,
            "M3 71h4a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2h-4a2 2 0 0 1-2-2v-4a2 2 0 0 1 2-2z"
        );
    }

    #[test]
    fn zero_lights_one_row() {
        let dots = view(vec![Some(0.0)]);
        assert_eq!((squares(&dots.lit), squares(&dots.off)), (1, 7));
    }

    #[test]
    fn above_the_top_lights_every_row() {
        let dots = view(vec![Some(120.0)]);
        assert_eq!((squares(&dots.lit), squares(&dots.off)), (8, 0));
    }

    #[test]
    fn a_gap_is_an_empty_column() {
        let dots = view(vec![Some(85.0), None, Some(85.0)]);
        assert_eq!((dots.width, dots.height), (30, 80));
        assert_eq!((squares(&dots.lit), squares(&dots.off)), (16, 0));
        assert!(starts(&dots.lit).iter().all(|start| {
            let x = start.split(' ').next();
            x == Some("3") || x == Some("23")
        }));
    }

    #[test]
    fn all_empty_draws_nothing_and_says_so() {
        let dots = view(vec![None; 24]);
        assert_eq!((dots.width, dots.height), (240, 80));
        assert_eq!((dots.lit.as_str(), dots.off.as_str()), ("", ""));
        assert_eq!(dots.label, "CPU for 2 hours: no readings");
    }

    #[test]
    fn dots_label_gives_lowest_highest_and_now() {
        let dots = view(vec![Some(61.4), None, Some(41.0), Some(52.0)]);
        assert_eq!(
            dots.label,
            "CPU for 2 hours: lowest 41 °C, highest 61 °C, now 52 °C"
        );
    }

    #[test]
    fn dots_label_has_no_now_when_the_newest_slot_is_empty() {
        let dots = view(vec![Some(41.0), Some(52.0), None]);
        assert_eq!(dots.label, "CPU for 2 hours: lowest 41 °C, highest 52 °C");
    }
}
