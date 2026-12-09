//! The startup screen: the counters, and a row per program with its state, cost, publisher, signature and place,
//! and what can be done with it.

use vitals_ipc::{
    ImpactLevel, SignatureState, StartupEntry, StartupImpact, StartupOverview, StartupSource,
};

use crate::format;
use crate::i18n::Locale;
use crate::views::disks::Tone;
use crate::views::network::Stat;
use crate::views::runners::Badge;

/// What the button of a row does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowAction {
    Toggle {
        enable: bool,
        label: &'static str,
        /// Said next to the button: UAC will ask
        admin_note: Option<&'static str>,
    },
    /// A part of Windows: no button, the reason instead
    Protected(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartupRow {
    /// Unique across the sources
    pub key: String,
    pub source: StartupSource,
    pub name: String,
    /// The name without the `.lnk` of a shortcut
    pub title: String,
    pub command: String,
    pub place: &'static str,
    pub state: Badge,
    pub off_since: Option<String>,
    /// None for a program that is off: it does not start, so it costs nothing
    pub impact: Option<Badge>,
    pub impact_detail: Option<String>,
    pub signature: Badge,
    pub publisher: String,
    pub action: RowAction,
}

/// What a program is for, said by `group_of`; the variants stand in the order the groups are drawn
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartupGroup {
    Games,
    Communication,
    Work,
    System,
    Media,
    /// A program no rule matches: not "system", which would read as "a part of Windows, leave it"
    Other,
}

impl StartupGroup {
    /// In the order the groups are drawn
    pub const ALL: [Self; 6] = [
        Self::Games,
        Self::Communication,
        Self::Work,
        Self::System,
        Self::Media,
        Self::Other,
    ];

    const fn index(self) -> usize {
        match self {
            Self::Games => 0,
            Self::Communication => 1,
            Self::Work => 2,
            Self::System => 3,
            Self::Media => 4,
            Self::Other => 5,
        }
    }
}

/// A card of the screen: a group that has programs, with its rows in the order of the core
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartupGroupRows {
    pub group: StartupGroup,
    pub title: &'static str,
    pub rows: Vec<StartupRow>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartupReady {
    pub stats: Vec<Stat>,
    /// In the order of `StartupGroup::ALL`, without the empty ones
    pub groups: Vec<StartupGroupRows>,
    pub boots_note: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartupView {
    Loading,
    Error(&'static str),
    Empty,
    Ready(StartupReady),
}

fn source_index(source: StartupSource) -> usize {
    StartupSource::ALL
        .iter()
        .position(|one| *one == source)
        .unwrap_or(0)
}

fn impact_badge(impact: Option<&StartupImpact>, locale: Locale) -> Badge {
    let texts = &locale.texts().startup;
    match impact.map(|impact| impact.level) {
        Some(ImpactLevel::High) => (texts.impact_high, Tone::Danger),
        Some(ImpactLevel::Medium) => (texts.impact_medium, Tone::Warn),
        Some(ImpactLevel::Low) => (texts.impact_low, Tone::Ok),
        None => (texts.impact_unmeasured, Tone::Accent),
    }
}

#[allow(
    clippy::cast_precision_loss,
    reason = "milliseconds of CPU in a sign-in are far below 2^53"
)]
fn seconds(ms: u64) -> f64 {
    ms as f64 / 1000.0
}

/// Below a second in milliseconds, below a megabyte in kilobytes: a calm program does not read as zero.
fn impact_detail(impact: &StartupImpact, locale: Locale) -> String {
    let texts = &locale.texts().startup;
    let cpu = if impact.cpu_ms < 1000 {
        (texts.milliseconds)(&format::count(impact.cpu_ms, locale))
    } else {
        (texts.seconds)(&format::decimal(seconds(impact.cpu_ms), locale))
    };
    let disk = if impact.disk_bytes < 1024 * 1024 {
        (texts.kilobytes)(&format::count(impact.disk_bytes.div_ceil(1024), locale))
    } else {
        format::bytes(impact.disk_bytes, locale)
    };
    (texts.impact_detail)(&cpu, &disk, impact.boots)
}

pub fn signature_badge(state: SignatureState, locale: Locale) -> Badge {
    let texts = &locale.texts().startup;
    match state {
        SignatureState::Valid => (texts.signature_valid, Tone::Ok),
        SignatureState::Invalid => (texts.signature_invalid, Tone::Danger),
        SignatureState::Unsigned => (texts.signature_unsigned, Tone::Warn),
        SignatureState::StoreApp => (texts.signature_store, Tone::Accent),
        SignatureState::NoFile => (texts.signature_no_file, Tone::Warn),
    }
}

/// The signer when the signature holds; else what the file says of itself, said to be unverified.
pub fn publisher_of(
    signer: Option<&String>,
    signature: SignatureState,
    company: Option<&String>,
    locale: Locale,
) -> String {
    let texts = &locale.texts().startup;
    match (signer, signature, company) {
        (Some(signer), SignatureState::Valid, _) => signer.clone(),
        (_, _, Some(company)) => (texts.publisher_unverified)(company),
        _ => texts.publisher_unknown.to_owned(),
    }
}

fn title_of(name: &str) -> String {
    name.strip_suffix(".lnk")
        .or_else(|| name.strip_suffix(".LNK"))
        .unwrap_or(name)
        .to_owned()
}

const GAMES: &[&str] = &[
    "steam",
    "epicgames",
    "epic games",
    "battle.net",
    "blizzard",
    "riot",
    "ubisoft",
    "uplay",
    "eadesktop",
    "ea app",
    "galaxyclient",
    "gog galaxy",
    "xbox",
    "playnite",
    "rockstar",
    "overwolf",
    "faceit",
    "medal",
];

const COMMUNICATION: &[&str] = &[
    "discord",
    "telegram",
    "whatsapp",
    "skype",
    "teams",
    "slack",
    "zoom",
    "viber",
    "signal",
    "thunderbird",
    "outlook",
];

const MEDIA: &[&str] = &[
    "spotify",
    "itunes",
    "apple music",
    "vlc",
    "obs64",
    "obs studio",
    "yandex music",
    "aimp",
    "foobar2000",
    "audacity",
    "plex",
    "potplayer",
    "deezer",
];

const WORK: &[&str] = &[
    "visual studio",
    "vscode",
    "jetbrains",
    "docker",
    "github",
    "onedrive",
    "dropbox",
    "google drive",
    "googledrivefs",
    "notion",
    "obsidian",
    "office",
    "creative cloud",
    "figma",
    "1password",
    "bitwarden",
    "postman",
    "claude",
    "chatgpt",
];

/// The makers of the drivers and the hardware around the PC
const SYSTEM_MAKERS: &[&str] = &[
    "microsoft",
    "realtek",
    "nvidia",
    "advanced micro devices",
    "intel",
    "logitech",
    "razer",
    "corsair",
    "asustek",
    "micro-star",
    "gigabyte",
    "asrock",
    "steelseries",
    "synaptics",
];

/// The file name of an image, whatever the separator: the window may be built where `\` is no separator
fn file_name_of(image: &str) -> &str {
    image.rsplit(['\\', '/']).next().unwrap_or(image)
}

/// The group of a program by the first rule that matches, in this order: protected is system; then the keywords of
/// games, communication, media and work in the title, the image's file name, the signer and the company; then the
/// makers of hardware in the signer and the company; else other.
pub fn group_of(entry: &StartupEntry) -> StartupGroup {
    if entry.is_protected {
        return StartupGroup::System;
    }
    let image = entry
        .image
        .as_ref()
        .map(|image| file_name_of(&image.to_string_lossy()).to_lowercase());
    let makers = [entry.signer.as_ref(), entry.company.as_ref()]
        .into_iter()
        .flatten()
        .map(|maker| maker.to_lowercase())
        .collect::<Vec<_>>();
    let title = title_of(&entry.name).to_lowercase();
    let names = [Some(&title), image.as_ref()]
        .into_iter()
        .flatten()
        .chain(makers.iter())
        .collect::<Vec<_>>();
    let has = |keywords: &[&str]| {
        names
            .iter()
            .any(|name| keywords.iter().any(|keyword| name.contains(keyword)))
    };
    if has(GAMES) {
        StartupGroup::Games
    } else if has(COMMUNICATION) {
        StartupGroup::Communication
    } else if has(MEDIA) {
        StartupGroup::Media
    } else if has(WORK) || image.as_deref() == Some("code.exe") {
        StartupGroup::Work
    } else if makers
        .iter()
        .any(|maker| SYSTEM_MAKERS.iter().any(|keyword| maker.contains(keyword)))
    {
        StartupGroup::System
    } else {
        StartupGroup::Other
    }
}

fn row_of(entry: &StartupEntry, locale: Locale) -> StartupRow {
    let texts = &locale.texts().startup;
    let action = if entry.is_protected {
        RowAction::Protected(texts.protected)
    } else {
        RowAction::Toggle {
            enable: !entry.is_enabled,
            label: if entry.is_enabled {
                texts.turn_off
            } else {
                texts.turn_on
            },
            admin_note: entry.source.is_machine().then_some(texts.needs_admin),
        }
    };
    StartupRow {
        key: format!("{}:{}", source_index(entry.source), entry.name),
        source: entry.source,
        name: entry.name.clone(),
        title: title_of(&entry.name),
        command: entry.command.clone(),
        place: texts.sources[source_index(entry.source)],
        state: if entry.is_enabled {
            (texts.on, Tone::Ok)
        } else {
            (texts.off, Tone::Accent)
        },
        off_since: entry
            .disabled_at
            .and_then(format::local_time)
            .map(|time| (texts.off_since)(&format::date(time.date(), locale))),
        impact: entry
            .is_enabled
            .then(|| impact_badge(entry.impact.as_ref(), locale)),
        impact_detail: entry
            .impact
            .as_ref()
            .map(|impact| impact_detail(impact, locale)),
        signature: signature_badge(entry.signature, locale),
        publisher: publisher_of(
            entry.signer.as_ref(),
            entry.signature,
            entry.company.as_ref(),
            locale,
        ),
        action,
    }
}

fn stat(label: &str, value: usize, tone: Option<Tone>) -> Stat {
    Stat {
        label: label.to_owned(),
        value: value.to_string(),
        hint: None,
        tone: tone.filter(|_| value > 0),
    }
}

pub fn startup_view(
    answer: Option<Result<&StartupOverview, &'static str>>,
    locale: Locale,
) -> StartupView {
    let overview = match answer {
        None => return StartupView::Loading,
        Some(Err(message)) => return StartupView::Error(message),
        Some(Ok(overview)) => overview,
    };
    if overview.entries.is_empty() {
        return StartupView::Empty;
    }
    let texts = &locale.texts().startup;
    let entries = &overview.entries;
    let count =
        |test: fn(&StartupEntry) -> bool| entries.iter().filter(|entry| test(entry)).count();
    let stats = vec![
        stat(texts.stat_on, count(|entry| entry.is_enabled), None),
        stat(
            texts.stat_high,
            count(|entry| {
                entry
                    .impact
                    .is_some_and(|impact| impact.level == ImpactLevel::High)
            }),
            Some(Tone::Warn),
        ),
        stat(texts.stat_off, count(|entry| !entry.is_enabled), None),
        stat(
            texts.stat_unsigned,
            count(|entry| {
                matches!(
                    entry.signature,
                    SignatureState::Unsigned | SignatureState::Invalid
                )
            }),
            Some(Tone::Warn),
        ),
    ];
    let groups = StartupGroup::ALL
        .into_iter()
        .filter_map(|group| {
            let rows: Vec<StartupRow> = entries
                .iter()
                .filter(|entry| group_of(entry) == group)
                .map(|entry| row_of(entry, locale))
                .collect();
            (!rows.is_empty()).then(|| StartupGroupRows {
                group,
                title: texts.groups[group.index()],
                rows,
            })
        })
        .collect();
    StartupView::Ready(StartupReady {
        stats,
        groups,
        boots_note: if overview.measured_boots == 0 {
            texts.no_boots.to_owned()
        } else {
            (texts.boots)(overview.measured_boots)
        },
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn entry(name: &str, source: StartupSource) -> StartupEntry {
        StartupEntry {
            source,
            name: name.to_owned(),
            command: format!(r#""C:\Apps\{name}.exe""#),
            image: None,
            is_enabled: true,
            disabled_at: None,
            signature: SignatureState::Valid,
            signer: Some("Maker Inc.".to_owned()),
            company: Some("Maker".to_owned()),
            is_protected: false,
            impact: Some(StartupImpact {
                level: ImpactLevel::High,
                cpu_ms: 2361,
                disk_bytes: 72_855_552,
                boots: 5,
            }),
        }
    }

    fn ready(entries: Vec<StartupEntry>) -> StartupReady {
        let overview = StartupOverview {
            entries,
            measured_boots: 5,
        };
        match startup_view(Some(Ok(&overview)), Locale::Ru) {
            StartupView::Ready(ready) => ready,
            other => panic!("not ready: {other:?}"),
        }
    }

    fn row<'a>(ready: &'a StartupReady, name: &str) -> &'a StartupRow {
        ready
            .groups
            .iter()
            .flat_map(|group| &group.rows)
            .find(|row| row.name == name)
            .unwrap_or_else(|| panic!("no row {name}"))
    }

    fn classified(
        name: &str,
        image: Option<&str>,
        signer: Option<&str>,
        company: Option<&str>,
        is_protected: bool,
    ) -> StartupGroup {
        let mut one = entry(name, StartupSource::UserRun);
        one.image = image.map(PathBuf::from);
        one.signer = signer.map(str::to_owned);
        one.company = company.map(str::to_owned);
        one.is_protected = is_protected;
        group_of(&one)
    }

    #[test]
    fn the_states_before_the_list() {
        assert_eq!(startup_view(None, Locale::Ru), StartupView::Loading);
        assert_eq!(
            startup_view(Some(Err("x")), Locale::Ru),
            StartupView::Error("x")
        );
        let empty = StartupOverview {
            entries: Vec::new(),
            measured_boots: 0,
        };
        assert_eq!(
            startup_view(Some(Ok(&empty)), Locale::Ru),
            StartupView::Empty
        );
    }

    #[test]
    fn a_row_says_its_cost_and_who_signed_it() {
        let ready = ready(vec![entry("LGHUB", StartupSource::UserRun)]);
        let row = row(&ready, "LGHUB");
        assert_eq!(row.impact, Some(("Влияние высокое", Tone::Danger)));
        assert_eq!(
            row.impact_detail.as_deref(),
            Some("CPU 2,4 с · диск 69,5 МБ · входов: 5")
        );
        assert_eq!(row.publisher, "Maker Inc.");
        assert_eq!(
            row.action,
            RowAction::Toggle {
                enable: false,
                label: "Выключить",
                admin_note: None
            }
        );
        assert_eq!(ready.stats[1].value, "1");
    }

    #[test]
    fn an_entry_of_everyone_warns_of_uac_and_windows_has_no_button() {
        let mut machine = entry("Everything", StartupSource::MachineRun);
        machine.is_enabled = false;
        let mut windows = entry("SecurityHealth", StartupSource::MachineRun);
        windows.is_protected = true;
        let ready = ready(vec![machine, windows]);
        assert_eq!(
            row(&ready, "Everything").action,
            RowAction::Toggle {
                enable: true,
                label: "Включить",
                admin_note: Some("Windows спросит права администратора")
            }
        );
        assert_eq!(
            row(&ready, "SecurityHealth").action,
            RowAction::Protected("Часть Windows — только просмотр")
        );
    }

    #[test]
    fn a_calm_program_does_not_read_as_zero_and_an_off_one_has_no_impact() {
        let mut calm = entry("SecurityHealth", StartupSource::MachineRun);
        calm.impact = Some(StartupImpact {
            level: ImpactLevel::Low,
            cpu_ms: 38,
            disk_bytes: 10_240,
            boots: 5,
        });
        let mut off = entry("Steam", StartupSource::UserRun);
        off.is_enabled = false;
        let ready = ready(vec![calm, off]);
        assert_eq!(
            row(&ready, "SecurityHealth").impact_detail.as_deref(),
            Some("CPU 38 мс · диск 10 КБ · входов: 5")
        );
        assert_eq!(row(&ready, "Steam").impact, None);
    }

    #[test]
    fn an_unsigned_file_is_published_by_its_own_word_only() {
        let mut share = entry("ShareX.lnk", StartupSource::UserFolder);
        share.signature = SignatureState::Unsigned;
        share.signer = None;
        share.company = Some("ShareX Team".to_owned());
        share.impact = None;
        let ready = ready(vec![share]);
        let row = row(&ready, "ShareX.lnk");
        assert_eq!(row.title, "ShareX");
        assert_eq!(row.publisher, "ShareX Team — со слов файла, подписи нет");
        assert_eq!(row.impact, Some(("Влияние не измерено", Tone::Accent)));
        assert_eq!(ready.stats[3].value, "1");
        assert_eq!(ready.stats[3].tone, Some(Tone::Warn));
    }

    #[test]
    fn programs_are_classified_by_the_first_rule_that_matches() {
        use StartupGroup::{Communication, Games, Media, Other, System, Work};
        let cases = [
            (
                "Steam",
                Some(r"C:\Steam\steam.exe"),
                Some("Valve Corp."),
                None,
                false,
                Games,
            ),
            (
                "Discord",
                Some(r"C:\Discord\Update.exe"),
                Some("Discord Inc."),
                None,
                false,
                Communication,
            ),
            (
                "Spotify",
                Some(r"C:\Spotify\Spotify.exe"),
                None,
                None,
                false,
                Media,
            ),
            (
                "Docker Desktop",
                Some(r"C:\Docker\Docker Desktop.exe"),
                Some("Docker Inc"),
                None,
                false,
                Work,
            ),
            ("Visual Studio Code.lnk", None, None, None, false, Work),
            (
                "SecurityHealth",
                None,
                Some("Microsoft Windows"),
                None,
                true,
                System,
            ),
            (
                "RtkAudUService64",
                None,
                Some("Realtek Semiconductor Corp."),
                None,
                false,
                System,
            ),
            ("MyTool", None, None, None, false, Other),
            (
                "Microsoft Teams",
                None,
                Some("Microsoft Corporation"),
                None,
                false,
                Communication,
            ),
            ("Editor", Some(r"C:\Apps\Code.exe"), None, None, false, Work),
            ("Cloud", Some("/opt/DropBox"), None, None, false, Work),
            ("Updater", None, None, Some("Logitech"), false, System),
        ];
        for (name, image, signer, company, is_protected, expected) in cases {
            assert_eq!(
                classified(name, image, signer, company, is_protected),
                expected,
                "{name}"
            );
        }
    }

    #[test]
    fn groups_come_in_their_order_and_an_empty_one_is_not_drawn() {
        let mut steam = entry("Steam", StartupSource::UserRun);
        steam.image = Some(PathBuf::from(r"C:\Steam\steam.exe"));
        let tool = entry("MyTool", StartupSource::UserRun);
        let mut discord = entry("Discord", StartupSource::UserRun);
        discord.signer = Some("Discord Inc.".to_owned());
        let mut other_tool = entry("Another", StartupSource::UserRun);
        other_tool.signer = None;
        let ready = ready(vec![tool, discord, other_tool, steam]);
        let groups: Vec<_> = ready
            .groups
            .iter()
            .map(|group| (group.group, group.title, group.rows.len()))
            .collect();
        assert_eq!(
            groups,
            vec![
                (StartupGroup::Games, "Игры", 1),
                (StartupGroup::Communication, "Общение", 1),
                (StartupGroup::Other, "Другое", 2),
            ]
        );
    }
}
