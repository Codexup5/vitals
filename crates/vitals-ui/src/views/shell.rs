//! What the window frame shows beside the navigation: the crash streak in the title bar.

use vitals_ipc::ErrorsPart;

use super::disks::Tone;
use crate::i18n::Locale;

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
    use super::*;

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
}
