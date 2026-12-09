//! The updates screen: the winget packages with their versions, the job of the core, what the last run did, and the
//! tools the panel only opens.

use std::collections::BTreeSet;

use vitals_ipc::{
    Package, UpdateTools, UpdatesPhase, UpdatesStatus, UpgradeOutcome, UpgradeResult,
};

use crate::format;
use crate::i18n::Locale;
use crate::views::disks::Tone;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageRow {
    pub id: String,
    pub name: String,
    pub versions: String,
    pub is_open: bool,
    /// winget cut the id: the package is listed, not upgraded from the panel
    pub can_upgrade: bool,
    pub is_current: bool,
}

/// What a package is for: the core gives no category, so `group_of` guesses it from the id and the name
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateGroup {
    Development,
    Programs,
    Games,
}

impl UpdateGroup {
    /// In the order the groups are drawn
    pub const ALL: [Self; 3] = [Self::Development, Self::Programs, Self::Games];

    const fn index(self) -> usize {
        match self {
            Self::Development => 0,
            Self::Programs => 1,
            Self::Games => 2,
        }
    }
}

const DEVELOPMENT_IDS: [&str; 25] = [
    "git.",
    "github.",
    "microsoft.visualstudio",
    "microsoft.dotnet",
    "microsoft.powershell",
    "microsoft.windowsterminal",
    "microsoft.wsl",
    "openjs.",
    "python.",
    "rustlang.",
    "jetbrains.",
    "docker.",
    "golang.",
    "eclipseadoptium.",
    "oracle.jdk",
    "postman.",
    "kitware.",
    "llvm.",
    "anthropic.",
    "pnpm.",
    "yarn.",
    "neovim.",
    "notepad++.",
    "hashicorp.",
    "coreybutler.",
];

const DEVELOPMENT_NAMES: [&str; 6] = ["visual studio", "python", "node.js", "docker", "sdk", "jdk"];

const GAMES_IDS: [&str; 10] = [
    "valve.",
    "epicgames.",
    "blizzard.",
    "electronicarts.",
    "ubisoft.",
    "gog.",
    "riotgames.",
    "playnite.",
    "mojang.",
    "overwolf.",
];

const GAMES_NAMES: [&str; 3] = ["steam", "epic games", "battle.net"];

/// The group of a package: the winget id's prefix first, then the name's keywords; the first match wins and
/// nothing matched is "programs".
pub fn group_of(id: &str, name: &str) -> UpdateGroup {
    let id = id.to_lowercase();
    let name = name.to_lowercase();
    let has_prefix = |prefixes: &[&str]| prefixes.iter().any(|prefix| id.starts_with(prefix));
    let has_keyword = |keywords: &[&str]| keywords.iter().any(|word| name.contains(word));
    if has_prefix(&DEVELOPMENT_IDS) {
        UpdateGroup::Development
    } else if has_prefix(&GAMES_IDS) {
        UpdateGroup::Games
    } else if has_keyword(&DEVELOPMENT_NAMES) {
        UpdateGroup::Development
    } else if has_keyword(&GAMES_NAMES) {
        UpdateGroup::Games
    } else {
        UpdateGroup::Programs
    }
}

/// A card of the screen: a group that has packages, with its rows in the order of the core
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateGroupRows {
    pub group: UpdateGroup,
    pub title: &'static str,
    pub rows: Vec<PackageRow>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultLine {
    pub text: String,
    pub tone: Tone,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdatesView {
    Loading,
    Error(&'static str),
    NoWinget,
    Ready {
        /// When the list was checked, or what the job does now
        status_label: String,
        is_busy: bool,
        check_failed: bool,
        /// In the order of `UpdateGroup::ALL`, without the empty ones
        groups: Vec<UpdateGroupRows>,
        results: Vec<ResultLine>,
    },
}

/// The ids "Select all" checks: whatever winget can be told exactly.
pub fn selectable_ids(packages: &[Package]) -> BTreeSet<String> {
    packages
        .iter()
        .filter(|package| package.can_upgrade)
        .map(|package| package.id.clone())
        .collect()
}

/// `0x8A150108` for winget's HRESULTs, the number itself for an installer's code.
pub fn code_text(code: Option<i32>) -> String {
    match code {
        Some(code) if code < 0 => format!("0x{:08X}", code.cast_unsigned()),
        Some(code) => code.to_string(),
        None => "—".to_owned(),
    }
}

pub fn result_line(result: &UpgradeResult, locale: Locale) -> ResultLine {
    let texts = &locale.texts().updates;
    let name = result.name.as_str();
    let (text, tone) = match result.outcome {
        UpgradeOutcome::Done => match result.after.as_deref() {
            Some(after) if after != result.before => {
                ((texts.done)(name, &result.before, after), Tone::Ok)
            }
            after => (
                (texts.unchanged)(name, after.unwrap_or(&result.before)),
                Tone::Warn,
            ),
        },
        UpgradeOutcome::Open => ((texts.was_open)(name), Tone::Warn),
        UpgradeOutcome::NeedsRestart => ((texts.needs_restart)(name), Tone::Warn),
        UpgradeOutcome::HashMismatch => ((texts.hash_mismatch)(name), Tone::Warn),
        UpgradeOutcome::Declined => ((texts.declined)(name), Tone::Warn),
        UpgradeOutcome::Failed => ((texts.failed)(name, &code_text(result.code)), Tone::Danger),
    };
    ResultLine { text, tone }
}

fn status_label(status: &UpdatesStatus, locale: Locale) -> String {
    let texts = &locale.texts().updates;
    match status.phase {
        UpdatesPhase::Checking => texts.checking.to_owned(),
        UpdatesPhase::Upgrading => {
            let current = status.current.as_deref().map(|id| {
                status
                    .packages
                    .iter()
                    .find(|package| package.id == id)
                    .map_or(id, |package| package.name.as_str())
            });
            current.map_or_else(|| texts.checking.to_owned(), |name| (texts.upgrading)(name))
        }
        UpdatesPhase::Idle => status.checked_at.and_then(format::local_time).map_or_else(
            || texts.never_checked.to_owned(),
            |time| (texts.checked)(&format::date_time(time, locale)),
        ),
    }
}

/// The screen from the status of the core: `None` while the first answer is on its way.
pub fn updates_view(
    answer: Option<Result<&UpdatesStatus, &'static str>>,
    locale: Locale,
) -> UpdatesView {
    let status = match answer {
        None => return UpdatesView::Loading,
        Some(Err(message)) => return UpdatesView::Error(message),
        Some(Ok(status)) => status,
    };
    if status.no_winget {
        return UpdatesView::NoWinget;
    }
    let texts = &locale.texts().updates;
    let mut buckets: [Vec<PackageRow>; 3] = Default::default();
    for package in &status.packages {
        let group = group_of(&package.id, &package.name);
        buckets[group.index()].push(PackageRow {
            id: package.id.clone(),
            name: package.name.clone(),
            versions: (texts.versions)(&package.installed, &package.available),
            is_open: package.is_open,
            can_upgrade: package.can_upgrade,
            is_current: status.current.as_deref() == Some(package.id.as_str()),
        });
    }
    let groups = UpdateGroup::ALL
        .into_iter()
        .zip(buckets)
        .filter(|(_, rows)| !rows.is_empty())
        .map(|(group, rows)| UpdateGroupRows {
            group,
            title: texts.groups[group.index()],
            rows,
        })
        .collect();
    UpdatesView::Ready {
        status_label: status_label(status, locale),
        is_busy: status.phase != UpdatesPhase::Idle,
        check_failed: status.check_failed,
        groups,
        results: status
            .results
            .iter()
            .map(|result| result_line(result, locale))
            .collect(),
    }
}

/// `ASRock X870 Pro RS · version 4.60 of 17/09/2026`, or nothing when Windows did not say.
pub fn firmware_line(tools: &UpdateTools, locale: Locale) -> Option<String> {
    let firmware = &tools.firmware;
    let version = firmware.version.as_deref()?;
    let missing = locale.texts().common.missing;
    let released = firmware
        .released
        .as_deref()
        .and_then(|day| chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").ok())
        .map_or_else(|| missing.to_owned(), |day| format::date(day, locale));
    Some((locale.texts().updates.firmware_line)(
        firmware.board.as_deref().unwrap_or(missing),
        version,
        &released,
    ))
}

#[cfg(test)]
mod tests {
    use vitals_ipc::Firmware;

    use super::*;

    fn package(id: &str, can_upgrade: bool) -> Package {
        Package {
            id: id.to_owned(),
            name: format!("{id} app"),
            installed: "1.0".to_owned(),
            available: "2.0".to_owned(),
            source: "winget".to_owned(),
            is_open: false,
            can_upgrade,
        }
    }

    fn status(phase: UpdatesPhase) -> UpdatesStatus {
        UpdatesStatus {
            phase,
            checked_at: None,
            check_failed: false,
            no_winget: false,
            packages: vec![package("A", true), package("Cut…", false)],
            current: None,
            results: Vec::new(),
        }
    }

    #[test]
    fn select_all_leaves_out_what_winget_cannot_be_told() {
        let ids = selectable_ids(&status(UpdatesPhase::Idle).packages);
        assert_eq!(ids.into_iter().collect::<Vec<_>>(), ["A"]);
    }

    #[test]
    fn the_status_says_what_the_job_does() {
        let mut upgrading = status(UpdatesPhase::Upgrading);
        upgrading.current = Some("A".to_owned());
        let UpdatesView::Ready {
            status_label,
            is_busy,
            groups,
            ..
        } = updates_view(Some(Ok(&upgrading)), Locale::En)
        else {
            panic!("ready");
        };
        assert_eq!(status_label, "Updating: A app");
        assert!(is_busy);
        let rows = &groups[0].rows;
        assert!(rows[0].is_current);
        assert_eq!(rows[0].versions, "1.0 → 2.0");

        let UpdatesView::Ready { status_label, .. } =
            updates_view(Some(Ok(&status(UpdatesPhase::Idle))), Locale::En)
        else {
            panic!("ready");
        };
        assert_eq!(status_label, "Not checked yet");
    }

    #[test]
    fn no_winget_and_no_answer_have_their_own_states() {
        let mut missing = status(UpdatesPhase::Idle);
        missing.no_winget = true;
        assert_eq!(
            updates_view(Some(Ok(&missing)), Locale::En),
            UpdatesView::NoWinget
        );
        assert_eq!(updates_view(None, Locale::En), UpdatesView::Loading);
    }

    #[test]
    fn a_package_goes_to_the_group_of_its_id_then_its_name() {
        let cases = [
            ("Git.Git", "Git", UpdateGroup::Development),
            (
                "Microsoft.VisualStudioCode",
                "Visual Studio Code",
                UpdateGroup::Development,
            ),
            (
                "Microsoft.DotNet.SDK.8",
                ".NET SDK 8",
                UpdateGroup::Development,
            ),
            ("Valve.Steam", "Steam", UpdateGroup::Games),
            ("Mozilla.Firefox", "Firefox", UpdateGroup::Programs),
            ("Microsoft.Edge", "Microsoft Edge", UpdateGroup::Programs),
            ("Python.Python.3…", "Python 3", UpdateGroup::Development),
            ("SomeVendor.Tool…", "Steam Link", UpdateGroup::Games),
            (
                "Canon.DigitalPhotoProfessional",
                "Digital Photo Professional",
                UpdateGroup::Programs,
            ),
            ("git.git", "x", UpdateGroup::Development),
        ];
        for (id, name, group) in cases {
            assert_eq!(group_of(id, name), group, "{id}");
        }
    }

    #[test]
    fn the_rows_split_into_groups_in_their_order_and_an_empty_group_is_not_drawn() {
        let mut listed = status(UpdatesPhase::Idle);
        listed.packages = vec![
            package("Valve.Steam", true),
            package("Mozilla.Firefox", true),
            package("Git.Git", true),
            package("Vendor.Other", false),
        ];
        let UpdatesView::Ready { groups, .. } = updates_view(Some(Ok(&listed)), Locale::En) else {
            panic!("ready");
        };
        let shown: Vec<_> = groups
            .iter()
            .map(|group| {
                let ids: Vec<_> = group.rows.iter().map(|row| row.id.as_str()).collect();
                (group.group, group.title, ids)
            })
            .collect();
        assert_eq!(
            shown,
            [
                (UpdateGroup::Development, "Development", vec!["Git.Git"]),
                (
                    UpdateGroup::Programs,
                    "Programs",
                    vec!["Mozilla.Firefox", "Vendor.Other"]
                ),
                (UpdateGroup::Games, "Games", vec!["Valve.Steam"]),
            ]
        );

        listed.packages = vec![package("Git.Git", true)];
        let UpdatesView::Ready { groups, .. } = updates_view(Some(Ok(&listed)), Locale::En) else {
            panic!("ready");
        };
        assert_eq!(groups.len(), 1);
        listed.packages.clear();
        let UpdatesView::Ready { groups, .. } = updates_view(Some(Ok(&listed)), Locale::En) else {
            panic!("ready");
        };
        assert_eq!(groups.len(), 0);
    }

    fn result(outcome: UpgradeOutcome, after: Option<&str>, code: Option<i32>) -> UpgradeResult {
        UpgradeResult {
            id: "Git.Git".to_owned(),
            name: "Git".to_owned(),
            before: "2.51.2".to_owned(),
            after: after.map(str::to_owned),
            outcome,
            code,
        }
    }

    #[test]
    fn a_result_names_the_versions_or_what_to_do() {
        let done = result_line(
            &result(UpgradeOutcome::Done, Some("2.56.0.3"), None),
            Locale::En,
        );
        assert_eq!(done.text, "Git: 2.51.2 → 2.56.0.3");
        assert_eq!(done.tone, Tone::Ok);
        let same = result_line(
            &result(UpgradeOutcome::Done, Some("2.51.2"), None),
            Locale::En,
        );
        assert_eq!(same.tone, Tone::Warn);
        let failed = result_line(
            &result(
                UpgradeOutcome::Failed,
                None,
                Some(0x8A15_0108_u32.cast_signed()),
            ),
            Locale::En,
        );
        assert_eq!(failed.text, "Git: failed (code 0x8A150108)");
        assert_eq!(code_text(Some(1603)), "1603");
    }

    #[test]
    fn the_firmware_line_needs_a_version() {
        let tools = UpdateTools {
            has_gpu_tool: true,
            firmware: Firmware {
                board: Some("ASRock X870 Pro RS".to_owned()),
                version: Some("4.60".to_owned()),
                released: Some("2026-09-17".to_owned()),
            },
        };
        assert_eq!(
            firmware_line(&tools, Locale::En).as_deref(),
            Some("ASRock X870 Pro RS · version 4.60 of 17/09/2026")
        );
        let unknown = UpdateTools {
            has_gpu_tool: false,
            firmware: Firmware {
                board: None,
                version: None,
                released: None,
            },
        };
        assert_eq!(firmware_line(&unknown, Locale::En), None);
    }
}
