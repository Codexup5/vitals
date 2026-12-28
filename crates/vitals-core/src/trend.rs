//! The last two hours of a reading in equal slots, one per five-minute sample.
//!
//! Slots are counted from the newest sample, not from the clock, so a collector that drifts by a second leaves no
//! false gap.

use vitals_ipc::Trend;

pub const TREND_SLOTS: usize = 24;
pub const TREND_SECONDS: i64 = 7200;

const SLOT_SECONDS: i64 = 300;

/// The series of `samples`, pairs of Unix seconds and a value, oldest slot first; the last slot ends at `now`.
///
/// The latest sample of a slot wins; one after `now` or older than the first slot is skipped.
pub fn trend_of(samples: impl IntoIterator<Item = (i64, Option<f64>)>, now: i64) -> Trend {
    let mut past: Vec<(i64, Option<f64>)> = samples
        .into_iter()
        .filter(|&(time, _)| time <= now)
        .collect();
    past.sort_by_key(|&(time, _)| time);
    let mut slots = vec![None; TREND_SLOTS];
    let Some(&(newest, _)) = past.last() else {
        return Trend { slots };
    };
    let silent = now.saturating_sub(newest) / SLOT_SECONDS;
    for (time, value) in past {
        let age = newest.saturating_sub(time);
        let before_newest = age.saturating_add(SLOT_SECONDS / 2) / SLOT_SECONDS;
        let slot = usize::try_from(silent.saturating_add(before_newest))
            .ok()
            .and_then(|back| (TREND_SLOTS - 1).checked_sub(back))
            .and_then(|index| slots.get_mut(index));
        if let Some(slot) = slot {
            *slot = value;
        }
    }
    Trend { slots }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_700_000_000;

    /// 24 samples 301 s apart, the newest `silent` seconds old, each valued by its place.
    fn samples(silent: i64) -> Vec<(i64, Option<f64>)> {
        (0..24_i32)
            .map(|place| {
                let back = i64::from(23 - place);
                (NOW - silent - back * 301, Some(f64::from(place)))
            })
            .collect()
    }

    fn places() -> Vec<Option<f64>> {
        (0..24_i32).map(|place| Some(f64::from(place))).collect()
    }

    #[test]
    fn the_slots_cover_the_window() {
        assert_eq!(
            i64::try_from(TREND_SLOTS).unwrap() * SLOT_SECONDS,
            TREND_SECONDS
        );
    }

    #[test]
    fn a_drifting_collector_fills_every_slot() {
        assert_eq!(trend_of(samples(0), NOW).slots, places());
    }

    #[test]
    fn a_missing_sample_leaves_one_empty_slot() {
        let mut some = samples(0);
        some.remove(10);
        let mut expected = places();
        expected[10] = None;
        assert_eq!(trend_of(some, NOW).slots, expected);
    }

    #[test]
    fn a_silent_collector_leaves_the_last_slots_empty() {
        let slots = trend_of(samples(700), NOW).slots;
        assert_eq!(slots[21], Some(23.0));
        assert_eq!(slots[22..], [None, None]);
        assert_eq!(slots[0], Some(2.0));
    }

    #[test]
    fn no_samples_give_empty_slots() {
        assert_eq!(trend_of([], NOW).slots, vec![None; TREND_SLOTS]);
    }

    #[test]
    fn the_last_sample_of_a_slot_wins_and_those_outside_the_window_are_skipped() {
        let slots = trend_of(
            [
                (NOW - TREND_SECONDS, Some(1.0)),
                (NOW - 100, Some(2.0)),
                (NOW, Some(3.0)),
                (NOW + 1, Some(4.0)),
            ],
            NOW,
        )
        .slots;
        assert_eq!(slots[23], Some(3.0));
        assert_eq!(slots[..23], [None; 23]);
    }
}
