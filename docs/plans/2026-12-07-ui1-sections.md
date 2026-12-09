# Plan: every section of the window takes the layout the owner picked, over the components of part 1

Branch `feat/34-window-redesign`. Done means every Acceptance criterion holds. Each step is its own commit, and its step
gates are green after it, except a test step, whose tests may stay red until the next step; `kit-verify` runs once at
the end of the run. A step is a coherent chunk of work — one behaviour with every file it needs, not one file — and a
plan has at most 20 steps. The file is deleted after the merge.

UI-1 (#34), part 2 of 2: the overview and the ten section layouts of `docs/design/window-spec.json` (`groups.sections`),
on the same branch and in the same PR as part 1. The owner's decisions are in the intake
`.claude/logs/intake/c3535b33-7995-4352-b582-3b28d61e1ab7.md` ("Decisions (grill)").

**Runs after part 1, `docs/plans/2026-12-07-ui1-foundation.md`, and builds on what it leaves** (its steps and
decisions named in brackets):

- **Tokens** (part 1 step 3): the dark base layer `crates/vitals-ui/tokens/base.tokens.json`, the light layer
  `light.tokens.json`, the token names kept (`--color-*`, `--space-*`, `--font-size-*`), new `--radius-tile`,
  `--shadow-tile`, `--duration-motion`, `--size-row` (36 px), `--sidebar-width` (232 px).
- **Styles** (part 1 step 4): every `table` is zebra (`_base.scss`), inside a `.table-card` tile; `button.primary` is
  the filled accent button, `button.danger` the filled danger one; `.card` is the soft tile; `.tag` the filled pill.
- **Theme and language** (part 1 step 5, D3, D11): `Theme { System, Dark, Light }` in `preferences.rs`; the component
  `Appearance` in `crates/vitals-ui/src/ui/appearance.rs` (the language pair and the System/Dark/Light group) renders
  first on the Settings page; the sidebar has no switch any more.
- **Icons** (part 1 step 7): `crates/vitals-ui/src/ui/icons.rs` with `pub enum Icon` (overview, errors, disks, runners,
  sensors, startup, updates, network, optimize, settings, minimize, maximize, restore, close, alert, empty) and the
  `Glyph` component.
- **Widgets** (part 1 steps 7–8, D9) in `crates/vitals-ui/src/ui/widgets.rs`: `Failure` (same signature: message,
  retry, on_retry) renders the top banner; `Tag { tone, children }` is the filled pill; `Skeleton` (kind: block, rows
  of n, tiles of n; aria-busy); `Empty` (glyph and text, centered); `ConfirmDialog { open: Signal<bool>, title, body,
  confirm text, tone (primary or danger), on_confirm, on_cancel }`, a native `<dialog>` with `showModal()`.
- **Area chart** (part 1 step 9, D10): `crates/vitals-ui/src/views/chart.rs` with `AreaChart { ticks, times, series,
  hits }`, `Series { kind, label, stretches: Vec<Vec<(f64, f64)>> }`, `line_path`, `area_path`; the component
  `AreaChartFigure` in `crates/vitals-ui/src/ui/chart.rs`; the classes `.area-<kind>` and `.line-<kind>` in
  `_chart.scss`. Part 1 leaves the line-chart types of `views/network.rs` and `views/sensors.rs` for this plan to drop.
- **Shell** (part 1 steps 1, 10): `Section` in `vitals-ipc` (Overview, the eight modules, Settings), `Module::section()`
  in `modules.rs`; the sidebar lists `Section::ALL` with a glyph each and hides runners on `RUNNERS_PRESENT` = false;
  `crates/vitals-ui/src/ui/overview.rs` holds `OverviewPage` with the page heading only, the route `/` draws it, and
  `texts.rs` has `overview` (title, nav label).

## Acceptance

- Overview, walked at 1280×800 and at a window width of 720 px, in the dark and then the light theme (switched in
  Settings → Appearance): the window opens on `/`; it shows one tile per module of the side nav, in nav order, each
  with the module's line icon, its title, a reading in the 24 px tabular figure, a hint line and, when the reading has
  a tone, a pill with its word; clicking the Disks tile opens `/disks`, Back returns to `/`; at 720 px the tiles reflow
  to fewer columns with no horizontal scroll. Oracle: design — `docs/design/window-spec.json` `groups.sections.ov`
  ("8 cards with readings") and `groups.base` (soft tiles, compact), route `/`
- Errors, walked at 1280×800 and 720 px, dark and light: `/errors` shows the counters, an area chart of the daily
  crash-like events over 30 days (the range switch keeps 90 days and months), then a zebra table of the last seven
  days' events with the kind filter and the pages; choosing a kind filter changes the address and the table only.
  Oracle: design — `docs/design/window-spec.json` `groups.sections.er` ("30 days and the events of the week"), route
  `/errors`
- Disks, walked at 1280×800 and 720 px, dark and light: `/disks` shows one ring per volume, its letter and label under
  it, the used share in its centre and the free and total sizes under it; the drives' zebra table, the home treemap
  and the recommendations follow; checking a recommendation and pressing the clean button opens the centered confirm
  dialog that dims the window, and Cancel closes it with nothing deleted. Oracle: design —
  `docs/design/window-spec.json` `groups.sections.dk` ("Circular fill indicators") and `groups.components.dialog`,
  route `/disks`
- Sensors, walked at 1280×800 and 720 px, dark and light: `/sensors` shows the span switch (live, day, week) and a tile
  per sensor this PC reports, each with its current value and an area chart of the chosen span; switching to "day"
  redraws every tile's chart; a fans tile lists the fans with their speed. Oracle: design —
  `docs/design/window-spec.json` `groups.sections.sn` ("Each sensor with its history"), route `/sensors`
- Network, walked at 1280×800 and 720 px, dark and light: `/network` shows cards for the internet and the gateway
  (latency, loss and jitter, each with its area chart), the speed test card with its button, a card per adapter and a
  card per device of the last scan. Oracle: design — `docs/design/window-spec.json` `groups.sections.nw` ("Figures and
  devices as tiles"), route `/network`
- Startup, walked at 1280×800 and 720 px, dark and light: `/startup` shows the programs in the groups games,
  communication, work, system and media, and "Other" only when a program matched none (an empty group is not drawn),
  each row with its state, impact, publisher and its on/off button; the services section follows. Oracle: design —
  `docs/design/window-spec.json` `groups.sections.su` ("Games, communication, work, system, media") and this plan, D5,
  route `/startup`
- Updates, walked at 1280×800 and 720 px, dark and light: `/updates` shows the packages in the groups development,
  programs and games (an empty group is not drawn), the check and the update buttons work as before, and the tools card
  (GPU tool, firmware) follows. Oracle: design — `docs/design/window-spec.json` `groups.sections.up` ("Development,
  programs, games"), route `/updates`
- Runners, walked at 1280×800 and 720 px, dark and light (on this PC, which has runners): `/runners` shows a card per
  runner with its GitHub and local state pills and its labels, and Docker as its own card with its state and the
  containers by project; pressing the gaming mode button opens the centered confirm dialog, and Cancel closes it with
  no switch. Oracle: design — `docs/design/window-spec.json` `groups.sections.rn` ("Runners as cards, Docker as its own
  card"), route `/runners`
- Optimize, walked at 1280×800 and 720 px, dark and light: `/optimize` shows the three-step header Profile → Check →
  Apply; on Profile the focus chips and the machine line, Next goes to Check; Check lists the settings of the chosen
  focuses with their checks, Next asks the preview and goes to Apply; Apply shows every value "was → becomes" and the
  UAC line; the apply button opens the centered confirm dialog, and Cancel closes it with the journal unchanged; a
  Revert in the journal opens the same dialog, and Cancel closes it with the journal unchanged; Back returns to Check.
  Nothing is applied or reverted in the walk. Oracle: design — `docs/design/window-spec.json` `groups.sections.op`
  ("Profile, then check, then apply"), the intake decision "Optimize" and this plan, D7, route `/optimize`
- Settings, walked at 1280×800 and 720 px, dark and light: `/settings` shows the tabs Appearance, Alerts, Launch and
  Claude, one group each; a tab is in the address (`/settings?tab=alerts`) and survives a reload; Appearance switches
  the language (Русский, English) and the theme (System, Dark, Light), and System follows the Windows theme. Oracle:
  design — `docs/design/window-spec.json` `groups.sections.st` ("One settings group per tab") and the intake decision
  "Theme", route `/settings`
- The chart builder maps the input of the D2 case to exactly the stretches, tick, time and hits the case lists.
  Oracle: formula — this plan, D2
- The overview view model gives, for the fixture answers of each tile, the reading, hint and tone of the table D4,
  and no runners tile when `RUNNERS_PRESENT` answers `false`. Oracle: spec — this plan, D4, and the intake decision
  "Overview tiles"
- The startup classifier puts each fixture entry of the case list of D5 into the group the list names. Oracle:
  formula — this plan, D5
- The updates classifier puts each fixture package of the case list of D6 into the group the list names. Oracle:
  formula — this plan, D6
- The optimizer wizard moves between its stages, marks its steps and allows the apply exactly as the case table of D7
  says; an apply and a revert go through the confirm dialog, and without a preview the Apply stage is never shown.
  Oracle: formula — this plan, D7 (the case table)
- A ring of a volume used to 0 %, 50 % and 100 % draws a filled arc of 0, 131.947 and 263.894 units (±0.001) on a
  circle of radius 42. Oracle: formula — this plan, D10
- The week's table of the errors section asks the core for the events from 2026-12-01 when today is 2026-12-07.
  Oracle: formula — this plan, D9
- Each screen draws its five states with the components of part 1: `Skeleton` while loading, `Empty` (glyph and text)
  when there is nothing, the top banner (`Failure`) on a failure with the rest of the screen kept, the partial state of
  D3, the ready state. Oracle: spec — `.claude/rules/ui.md` §2 ("the five states", "A failed block keeps the rest of
  the screen alive") and `docs/design/window-spec.json` `groups.components`
- `docs/deviations.md` has a row for the sixth startup group "Other" beside the spec's five. Oracle: spec — the
  owner's answer of 2026-12-07 recorded in D5
- Every text added by this plan is in `crates/vitals-ui/src/texts.rs`, RU and EN, and no Cyrillic sits elsewhere.
  Oracle: spec — `CLAUDE.md` "Texts are ru and en" and `kit.json` `cyrillic.allow`
- `Cargo.toml`, `Cargo.lock` and `crates/vitals-ipc` are unchanged by this plan: no new dependency, no new command.
  Oracle: spec — the intake decision "Overview tiles … no new aggregate command" and the task of #34

## Decisions and trade-offs

- **D1 A section is one step, or a view-model step and a screen step.** The small sections (errors, disks, startup,
  updates, runners, settings) change view model, component, styles and texts in one step. The big ones (overview,
  sensors, network, optimize) split: the view-model step adds the new functions beside the old ones, so the screen
  still compiles; the screen step switches to them and deletes what nothing uses any more (the old chart models, their
  cases with them). Every step compiles and is green alone. The canon's criterion: a new screen touches its view
  model, its component, its texts and its styles (`.claude/rules/ui.md` §0). The names of part 1 are pinned in the
  header from its plan; where its code differs in a detail (a prop's name), the code wins and the step follows it.
- **D2 One chart builder for errors, sensors and network.** Part 1's `views/chart.rs` gives the types and the paths;
  the scaling from data to the plot lives today three times (errors, network, sensors importing network's
  `stretches_of`, `Tick`, `TimeLabel`, `Point`, `Stretch` and plot constants). Step 1 adds one builder to
  `views/chart.rs` and moves `nice_ceiling` there (DRY); the section steps use it and delete their own scaling.
  ```
  pub struct Plot { pub width: f64, pub height: f64, pub left: f64, pub top: f64, pub bottom: f64 }
  pub struct SeriesInput { pub kind: &'static str, pub label: String, pub points: Vec<(f64, Option<f64>)> }
  pub struct ChartInput { pub plot: Plot, pub x_from: f64, pub x_to: f64, pub y_max: f64, pub max_gap: f64,
      pub series: Vec<SeriesInput>, pub ticks: Vec<(f64, String)>, pub times: Vec<(f64, String)>,
      pub hits: Vec<(f64, String)> }
  pub fn area_chart(input: ChartInput) -> AreaChart
  ```
  x_px = left + (x − x_from) / (x_to − x_from) × (width − left); y_px = top + (height − top − bottom) × (1 −
  min(v, y_max) / y_max); a stretch breaks at a `None` and at a gap above `max_gap`; a tick is (value → y_px, label),
  a time (x → x_px, label), a hit (x → its column: width (width − left) / number of hits, starting half a column
  before x_px, and its title). A one-point stretch is kept, and `AreaChartFigure` draws it as a dot (part 1's
  `line_path` gives no path for one point). The case (the oracle): plot {width 120, height 60, left 20, top 0,
  bottom 20}, x 0..100, y_max 10, max_gap 10, one series with the points (0, 0), (10, 10), (20, none), (30, 5),
  (40, 5), (100, 10) → the stretches [(20, 40), (30, 0)], [(50, 20), (60, 20)], [(120, 0)]; the tick (5, "5") → y 20;
  the time (50, "m") → x 70; the hits (0, "a"), (100, "b") → columns of width 50 starting at −5 and 95.
  `nice_ceiling` keeps its cases: 0 → 1, 7 → 10, 11 → 20, 30 → 50.
- **D3 The five states per screen.** Loading is `Skeleton` in the shape of the ready layout (tiles of n for tiles,
  rings and cards, rows of n for lists, block for a chart); Empty is `Empty` with the section's glyph; Error is
  `Failure` (the top banner) with a retry above what still stands; Ready is the layout. Partial, per screen:

  | Screen   | Partial                                                                                          |
  | -------- | ------------------------------------------------------------------------------------------------ |
  | overview | some tiles failed: a banner "N sections did not answer" with one retry, the failed tiles say so  |
  | errors   | the chart stands and the week's table or the minidumps failed, or the reverse                     |
  | disks    | the rings stand and there is no home scan yet (the treemap's empty state offers the scan)         |
  | sensors  | no LibreHardwareMonitor (the note of today, no CPU temperature or fan tiles), or a span failed      |
  | network  | the figure cards stand and the devices or the speed test failed                                   |
  | startup  | the groups stand and the services failed                                                          |
  | updates  | the last check failed: the list of the check before stays under the banner; or the tools failed    |
  | runners  | GitHub access is partial or `gh` is missing (an information banner), or Docker is stopped          |
  | optimize | the wizard stands and the journal failed                                                          |
  | settings | the call of one tab failed; the other tabs work                                                   |

- **D4 Overview tiles: one per module, fed by the commands the sections already call.** No aggregate command (the
  intake: stage C restructures IPC per domain). Each tile has its own `LocalResource`, so a slow or failed command
  holds back only its tile. A tile reuses its section's helpers and thresholds — no new threshold is invented (DRY):
  `sensors::cpu_tone` and `gpu_tone`, the probe tone of `network`, `optimize::default_checks`, `runners_view`'s Docker
  label, `updates`' status label. Tiles follow `Module::ALL`; the runners tile is hidden when `RUNNERS_PRESENT`
  answers `false`, shown while it is unknown, as the nav does. A tile's glyph is the one the sidebar draws for
  `module.section()`, through one lookup in `ui/icons.rs` that both use. The sensors tile refetches on the sensors
  page's live interval (2 s) while the overview is open; the other tiles load once per visit.

  | Tile     | Command (args)               | Reading                                                   | Hint                                                     | Tone                                                                                   | Empty when            |
  | -------- | ---------------------------- | --------------------------------------------------------- | -------------------------------------------------------- | -------------------------------------------------------------------------------------- | --------------------- |
  | errors   | `HEALTH_OVERVIEW` `{days:30}` | days without a crash (`summary.days_without_crash`), "—" when none | crash-like events in 30 days: the sum over `CHART_KINDS` of `days` | Danger when days without a crash is 0; Warn when the 30-day sum is above 0; else Ok     | `first_day` is none    |
  | disks    | `DISKS_OVERVIEW`             | free bytes of the volume `C:` (the first volume without `C:`) | "used N %" of that volume                                 | the worst drive health: Unhealthy → Danger, Warning → Warn, all Healthy → Ok, else none | no volumes             |
  | runners  | `RUNNERS_OVERVIEW`           | "online/total" runners                                    | `runners_view`'s Docker label                             | all online → Ok, some offline → Warn, none online of one or more → Danger, no runners → none | no runners and Docker missing |
  | sensors  | `SENSORS_LIVE`               | CPU temperature, or CPU load when the PC gives no temperature | the first GPU's temperature, else RAM used                | `cpu_tone` of the temperature; none for a load                                          | no reading yet         |
  | startup  | `STARTUP_OVERVIEW`           | programs that start                                        | "N with high impact"                                      | Warn when N is above 0, else Ok                                                         | no entries             |
  | updates  | `UPDATES_STATUS`             | packages with an update                                    | `updates`' status label (checked when, or checking)       | Warn when above 0; Ok when 0 and checked; none when never checked                       | `no_winget`            |
  | network  | `NETWORK_OVERVIEW`           | the last sample's internet latency                         | loss and jitter, as the network section says them          | the network section's probe tone                                                        | no samples             |
  | optimize | `OPTIMIZE_OVERVIEW`          | base settings still to apply: `default_checks(overview, &[])`'s length | "N of M base settings hold"                               | Accent when above 0, else Ok                                                            | never                  |

  A tone is never colour alone: the pill (`Tag`) says "OK", "Attention" or "Problem" (RU "В норме", "Внимание",
  "Проблема").
- **D5 Startup groups are classified in the view model; unmatched programs go to "Other".** The core gives no
  category (`StartupEntry` has source, name, command, image, signature, signer, company, protection, impact). The
  owner decided on 2026-12-07: a program that matches no rule goes to a sixth group "Other" («Другое»), drawn last and
  only when not empty — an unknown program under "system" would read as "a part of Windows, leave it". This departs
  from the spec's five groups and is recorded in `docs/deviations.md` by step 10. The rule, applied in this order,
  the first match wins; a keyword matches as a case-insensitive substring of the title (the name without `.lnk`), the
  image's file name, the signer or the company:

  1. **system** — the entry is protected (a part of Windows).
  2. **games** — `steam`, `epicgames`, `epic games`, `battle.net`, `blizzard`, `riot`, `ubisoft`, `uplay`, `eadesktop`,
     `ea app`, `galaxyclient`, `gog galaxy`, `xbox`, `playnite`, `rockstar`, `overwolf`, `faceit`, `medal`.
  3. **communication** — `discord`, `telegram`, `whatsapp`, `skype`, `teams`, `slack`, `zoom`, `viber`, `signal`,
     `thunderbird`, `outlook`.
  4. **media** — `spotify`, `itunes`, `apple music`, `vlc`, `obs64`, `obs studio`, `yandex music`, `aimp`,
     `foobar2000`, `audacity`, `plex`, `potplayer`, `deezer`.
  5. **work** — `visual studio`, `vscode`, `jetbrains`, `docker`, `github`, `onedrive`, `dropbox`, `google drive`,
     `googledrivefs`, `notion`, `obsidian`, `office`, `creative cloud`, `figma`, `1password`, `bitwarden`, `postman`,
     `claude`, `chatgpt`; or the image's file name is exactly `code.exe`.
  6. **system** — the signer or the company contains `microsoft`, `realtek`, `nvidia`, `advanced micro devices`,
     `intel`, `logitech`, `razer`, `corsair`, `asustek`, `micro-star`, `gigabyte`, `asrock`, `steelseries`,
     `synaptics`.
  7. **other** — nothing matched.

  Groups are drawn in the order games, communication, work, system, media, other; an empty group is not drawn.
  Cases (the oracle of the classifier test): Steam (image `steam.exe`, signer "Valve Corp.") → games; Discord (title
  "Discord", image `Update.exe`, signer "Discord Inc.") → communication; Spotify (image `Spotify.exe`) → media; Docker
  Desktop (image `Docker Desktop.exe`, signer "Docker Inc") → work; a shortcut "Visual Studio Code.lnk" → work;
  SecurityHealth (protected, signer "Microsoft Windows") → system; RtkAudUService64 (signer "Realtek Semiconductor
  Corp.") → system; MyTool (unsigned, no company) → other; Microsoft Teams (signer "Microsoft Corporation") →
  communication (rule 3 comes before rule 6). Alternative: a category in the core — rejected, no IPC change in this
  plan (D4). KISS: a keyword table, no scoring.
- **D6 Update groups are classified in the view model.** The core gives no category (`Package` has id, name,
  versions, source). The rule: the winget id's prefix (case-insensitive) first, then the name's keywords; the first
  match wins, nothing matched is **programs**.

  - **development** — id prefixes `Git.`, `GitHub.`, `Microsoft.VisualStudio`, `Microsoft.DotNet`,
    `Microsoft.PowerShell`, `Microsoft.WindowsTerminal`, `Microsoft.WSL`, `OpenJS.`, `Python.`, `Rustlang.`,
    `JetBrains.`, `Docker.`, `GoLang.`, `EclipseAdoptium.`, `Oracle.JDK`, `Postman.`, `Kitware.`, `LLVM.`,
    `Anthropic.`, `pnpm.`, `Yarn.`, `Neovim.`, `Notepad++.`, `Hashicorp.`, `CoreyButler.`; name keywords `visual
    studio`, `python`, `node.js`, `docker`, `sdk`, `jdk`.
  - **games** — id prefixes `Valve.`, `EpicGames.`, `Blizzard.`, `ElectronicArts.`, `Ubisoft.`, `GOG.`, `RiotGames.`,
    `Playnite.`, `Mojang.`, `Overwolf.`; name keywords `steam`, `epic games`, `battle.net`.
  - **programs** — the rest.

  Groups are drawn in the order development, programs, games; an empty group is not drawn; the select-all and the
  update run work across the groups as today. Cases: `Git.Git` → development; `Microsoft.VisualStudioCode` →
  development; `Microsoft.DotNet.SDK.8` → development; `Valve.Steam` → games; `Mozilla.Firefox` → programs;
  `Microsoft.Edge` → programs; a cut id `Python.Python.3…` → development; a cut id `SomeVendor.Tool…` with the name
  "Steam Link" → games; `Canon.DigitalPhotoProfessional` with the name "Digital Photo Professional" → programs.
- **D7 The optimizer wizard is a view model over the 11a flow; apply and revert both confirm.** The focuses are the
  profile; the stages are `WizardStage::{Profile, Check, Apply}`, held in a signal (a reload starts at Profile: the
  plan must be read from the machine again, so it must not survive). Functions in `views/optimize.rs`:
  `next_stage(stage, to_apply, has_plan) -> WizardStage`, `previous_stage(stage) -> WizardStage`,
  `wizard_view(stage, to_apply, plan: Option<&OptimizePlan>, is_busy, is_reverting) -> WizardView` with
  `WizardView { stage, marks: [StepMark; 3], can_next, can_apply }` and `StepMark::{Done, Current, Ahead}`. The
  stage shown is Check whenever there is no plan (a changed focus or check drops the plan, as the 11a effect does).
  Next on Check asks `OPTIMIZE_PREVIEW` and goes to Apply on its answer. The apply button opens `ConfirmDialog` (tone
  primary, its title the apply label, its body the rights line: the UAC prompt and the restore point); only its
  confirm calls `OPTIMIZE_APPLY` within `UAC_DEADLINE_MS`. The journal stays under the wizard at every stage. The owner
  decided on 2026-12-07 that a revert confirms too: Revert opens `ConfirmDialog` (tone primary, the run's label and
  the UAC line) before `OPTIMIZE_REVERT`, since a revert also writes HKLM under UAC — 11a reverted on one click.
  11b–11d add stages later. A plan is empty when its `admin` and `user` lists are both empty. Case table (the
  oracle):

  | Call                                                                        | Expected                                                                  |
  | --------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
  | `next_stage(Profile, 0, false)`                                             | `Check`                                                                   |
  | `next_stage(Check, 0, false)`                                               | `Check`                                                                   |
  | `next_stage(Check, 3, false)`                                               | `Check`                                                                   |
  | `next_stage(Check, 3, true)`                                                | `Apply`                                                                   |
  | `next_stage(Apply, 3, true)`                                                | `Apply`                                                                   |
  | `previous_stage(Apply)`, `previous_stage(Check)`, `previous_stage(Profile)` | `Check`, `Profile`, `Profile`                                             |
  | `wizard_view(Profile, 0, None, false, false)`                               | stage `Profile`, marks `[Current, Ahead, Ahead]`, `can_next` true, `can_apply` false |
  | `wizard_view(Check, 0, None, false, false)`                                 | stage `Check`, marks `[Done, Current, Ahead]`, `can_next` false           |
  | `wizard_view(Check, 2, None, false, false)`                                 | `can_next` true                                                           |
  | `wizard_view(Check, 2, None, true, false)`                                  | `can_next` false (a preview is on its way)                                |
  | `wizard_view(Apply, 2, None, false, false)`                                 | stage `Check` (no plan, no Apply)                                         |
  | `wizard_view(Apply, 2, Some(plan with one admin item), false, false)`       | stage `Apply`, marks `[Done, Done, Current]`, `can_next` false, `can_apply` true |
  | `wizard_view(Apply, 0, Some(plan with only already_done), false, false)`    | `can_apply` false                                                         |
  | `wizard_view(Apply, 2, Some(plan with one user item), true, false)`         | `can_apply` false (busy)                                                  |
  | `wizard_view(Apply, 2, Some(plan with one user item), false, true)`         | `can_apply` false (a revert runs)                                         |

- **D8 Settings tabs: four groups, the tab in the address.** `SettingsTab::{Appearance, Alerts, Launch, Claude}` with
  the codes `appearance`, `alerts`, `launch`, `claude`, read from `?tab=`, Appearance when absent or unknown (the
  canon: what survives a reload lives in the address). The tabs are `a href` links with `aria-current` (navigation is
  a link, `.claude/rules/ui.md` §3). Appearance draws part 1's `Appearance` (moved from the top of the page into the
  tab); Alerts the Telegram group of today; Launch the autostart; Claude the MCP connect. Cases: each code reads back;
  `?tab=nope` and no `tab` → Appearance.
- **D9 Errors: the chart of the range, the table of the week.** The area chart draws, per day (or month) of the
  range, the sum over `CHART_KINDS` through `chart::area_chart` (x = the index of the day, `max_gap` 1); the range
  switch (30 days by default, 90 days, months) stays — removing it would delete a feature nobody asked to delete. The
  week's table asks `HEALTH_EVENTS` with `from` = `week_from(today)` = today − 6 days as `%Y-%m-%d` (2026-12-07 →
  `2026-12-01`), `to` none; kinds and page stay in the address. The stacked bar chart, its textures and its model go;
  the per-kind colour tokens stay, the feed's kind marks use them. The days table under the chart stays as the chart's
  text alternative, in a `details`.
- **D10 Disks rings: SVG circle geometry in the view model.** A ring is a circle of radius 42 in a 100×100 view box,
  circumference C = 2π·42 ≈ 263.894; the filled arc is `used_percent / 100 × C` (`stroke-dasharray` "arc C"), starting
  at 12 o'clock. `ring_of(used_percent: u8) -> Ring { arc, circumference }`: 0 → 0, 50 → 131.947, 100 → 263.894.
  The ring's stroke is the accent; its centre says the used share, so the state is never colour alone.
- **D11 Sensors tiles.** One tile per metric of `SensorPoint` that has a value in the reading or a point in the span:
  CPU load, CPU temperature, CPU clock, RAM used, GPU temperature, GPU load, GPU power; each with the current value
  from the live reading, the tone of `cpu_tone`/`gpu_tone` for the temperatures, and an `AreaChart` of the span built
  by `chart::area_chart` on a tile plot (the `--size-tile-chart` height, no ticks). A fans tile lists the fans (no
  history exists for them). The metric switch (load or temperature) goes: every sensor has its own chart now. The
  reading tables (system, GPU) stay below in `.table-card`s.
- **D12 Network cards.** Figure cards: internet and gateway (latency, loss, jitter, and an `AreaChart` of the latency
  over the day; the samples table stays as the charts' text alternative in a `details`), the speed test (last
  download and upload, its button), the link (adapter link speed). A card per adapter; a card per device (name or
  maker, address, MAC with the random-MAC note, role, online and new pills); the scan button stays.
- **D13 Runners cards.** A card per runner (name, repo, the GitHub and local state pills, labels, busy); Docker as
  one card (state pill, the containers by project in a table, the gaming and work mode buttons); the gaming confirm
  moves from the inline `.confirm` block to `ConfirmDialog`, as the cleanup confirm of disks does (tone danger for
  the cleanup, primary for the mode).
- **D14 New size tokens:** `size.tile-min` 200 px (two tile columns at a 720 px window beside the 232 px nav),
  `size.ring` 96 px, `size.tile-chart` 64 px; role `size`, multiples of 4 (`design/grid`), beside `size.row` of part 1
  in `base.tokens.json`; `_tokens.scss` is regenerated by `cargo xtask tokens`.
- **D15 No new dependency, no IPC change.** Everything here is drawn from the answers the window already gets; SVG
  geometry is plain arithmetic in `views/`.

**Out of scope:** the tokens of part 1, the theme preference, the title bar, the nav, the shared components and the tray
(part 1); a category from the core (stage C); new optimizer stages (11b–11d); any change to the 90-day and monthly
views of errors beyond keeping their switch; deleting the per-kind colour tokens.

## Steps

- [x] **1 One chart builder over the area chart** (D2)
  - Files: `crates/vitals-ui/src/views/chart.rs` — Plot, SeriesInput, ChartInput and area_chart filling part 1's
    AreaChart; nice_ceiling moved here with its cases; the case of D2; `crates/vitals-ui/src/views/errors.rs` —
    nice_ceiling deleted, its users import it from chart; `crates/vitals-ui/src/views/network.rs` — nice_ceiling
    imported from chart; `crates/vitals-ui/src/ui/chart.rs` — AreaChartFigure draws a one-point stretch as a dot;
    `crates/vitals-ui/styles/_chart.scss` — the dot of a series in its line colour
  - Executor: implementer
  - Check: `cargo test -p vitals-ui --locked views::chart`
  - Commit: `feat(ui): one chart builder for the area charts`
- [x] **2 The overview tiles as data** (D3, D4)
  - Files: `crates/vitals-ui/src/views/overview.rs` — create: TileView (Loading, Error, Empty, Ready with reading,
    hint, tone), one builder per module from its answer, overview_view over the tiles (Loading when all load, Error
    when all failed, Partial with the failed count, Ready), runners tile dropped on a false presence; cases of every
    row of D4 and of the runners presence; `crates/vitals-ui/src/views/mod.rs` — the module;
    `crates/vitals-ui/src/views/sensors.rs` — cpu_tone and gpu_tone made pub(crate);
    `crates/vitals-ui/src/views/network.rs` — the probe tone made a pub(crate) function the tile and probe_stat share;
    `crates/vitals-ui/src/texts.rs` — the overview struct of part 1 extended (tile hints, tone words, partial banner),
    RU and EN
  - Executor: implementer
  - Check: `cargo test -p vitals-ui --locked views::overview`
  - Commit: `feat(ui): the overview tiles view model`
- [x] **3 The overview screen** (D3, D4, D14)
  - Files: `crates/vitals-ui/src/ui/overview.rs` — OverviewPage under its heading: a tile per module as an `a href`
    to its section with its Glyph, title, reading, hint and Tag, a LocalResource per command, the sensors tile on the
    2 s interval, the five states with Skeleton, Empty and Failure; `crates/vitals-ui/src/ui/icons.rs` — one pub
    lookup of the Icon of a Section; `crates/vitals-ui/src/ui/layout.rs` — the sidebar uses that lookup;
    `crates/vitals-ui/styles/_overview.scss` — create: the tile grid (auto-fill, minmax of --size-tile-min), the tile;
    `crates/vitals-ui/styles/main.scss` — the use; `crates/vitals-ui/tokens/base.tokens.json` — the size tokens of
    D14; `crates/vitals-ui/styles/_tokens.scss` — regenerated by cargo xtask tokens
  - Executor: implementer
  - Check: `cargo test -p vitals-ui --locked views::overview`
  - Commit: `feat(ui): the overview of eight tiles`
- [x] **4 Errors: the area chart and the week's table** (D2, D3, D9)
  - Files: `crates/vitals-ui/src/views/errors.rs` — the chart of the range through area_chart, week_from with its
    case, the bar chart model, its constants and its cases deleted; `crates/vitals-ui/src/ui/errors.rs` —
    AreaChartFigure in place of the bars and ChartTextures, the week's events in the table (from = week_from of
    today), Failure, Skeleton and Empty for the blocks, the days table in a details;
    `crates/vitals-ui/styles/_chart.scss` — the bar rules deleted; `crates/vitals-ui/src/texts.rs` — the week's titles
    and hints, the bar texts no longer used deleted, RU and EN
  - Executor: implementer
  - Check: `cargo test -p vitals-ui --locked views::errors`, `cargo test -p vitals-ui --locked views::chart`
  - Commit: `feat(ui): errors as an area chart and the week's events`
- [x] **5 Disks: rings per volume** (D3, D10)
  - Files: `crates/vitals-ui/src/views/disks.rs` — Ring and ring_of with the cases of D10, VolumeRow carries its ring;
    `crates/vitals-ui/src/ui/disks.rs` — the volumes as rings (--size-ring), the drives in the table with health
    pills, the five states; `crates/vitals-ui/src/ui/cleanup.rs` — the confirmation in ConfirmDialog (tone danger) in
    place of the inline block; `crates/vitals-ui/styles/_disks.scss` — the ring grid and the ring, the meter rules
    deleted; `crates/vitals-ui/src/texts.rs` — the ring's labels, RU and EN
  - Executor: implementer
  - Check: `cargo test -p vitals-ui --locked views::disks`, `cargo test -p vitals-ui --locked views::cleanup`
  - Commit: `feat(ui): disks as rings with a dialog cleanup confirm`
- [x] **6 Sensors tiles as data** (D2, D11)
  - Files: `crates/vitals-ui/src/views/sensors.rs` — SensorTile and sensor_tiles beside the old chart model: a tile
    per metric of D11 with its value, tone and an AreaChart of the span through area_chart, the fans tile; cases for a
    PC with and without a GPU and without LibreHardwareMonitor; `crates/vitals-ui/src/texts.rs` — the tile titles, RU
    and EN
  - Executor: implementer
  - Check: `cargo test -p vitals-ui --locked views::sensors`
  - Commit: `feat(ui): the sensor tiles view model`
- [x] **7 The sensors screen of tiles** (D1, D3, D11)
  - Files: `crates/vitals-ui/src/ui/sensors.rs` — the span switch over a grid of tiles each with AreaChartFigure, the
    readings in tables, the five states; `crates/vitals-ui/src/views/sensors.rs` — the two-line chart model, Metric,
    the imports of network's chart pieces and their cases deleted; `crates/vitals-ui/styles/_sensors.scss` — the tile
    grid; `crates/vitals-ui/styles/_chart.scss` — the sensors line rules deleted; `crates/vitals-ui/src/texts.rs` —
    the metric switch texts deleted, RU and EN
  - Executor: implementer
  - Check: `cargo test -p vitals-ui --locked views::sensors`
  - Commit: `feat(ui): sensors as tiles with their history`
- [x] **8 Network cards as data** (D2, D12)
  - Files: `crates/vitals-ui/src/views/network.rs` — the figure cards (internet, gateway with an AreaChart of the day
    through area_chart, speed, link), the adapter and device cards beside the old model; cases for no samples, no
    gateway, a lost probe, a random MAC; `crates/vitals-ui/src/texts.rs` — the card titles, RU and EN
  - Executor: implementer
  - Check: `cargo test -p vitals-ui --locked views::network`
  - Commit: `feat(ui): the network cards view model`
- [x] **9 The network screen of cards** (D1, D3, D12)
  - Files: `crates/vitals-ui/src/ui/network.rs` — the figure cards with AreaChartFigure, the speed card, the adapter
    and device card grids, the samples table in a details, the five states; `crates/vitals-ui/src/views/network.rs` —
    LatencyChart, latency_chart, Tick, TimeLabel, Point, Stretch, stretches_of, the plot constants and their cases
    deleted; `crates/vitals-ui/styles/_network.scss` — the card grids; `crates/vitals-ui/styles/_chart.scss` — the
    latency line rules deleted; `crates/vitals-ui/src/texts.rs` — the texts nothing uses deleted, RU and EN
  - Executor: implementer
  - Check: `cargo test -p vitals-ui --locked views::network`
  - Commit: `feat(ui): network figures and devices as cards`
- [x] **10 Startup in groups** (D3, D5)
  - Files: `crates/vitals-ui/src/views/startup.rs` — StartupGroup and group_of by the rule of D5, StartupReady
    carries the groups in their order, the cases of D5; `crates/vitals-ui/src/ui/startup.rs` — a card per non-empty
    group with its rows and pills, the services section in a table, the five states;
    `crates/vitals-ui/styles/_startup.scss` — create: the group cards; `crates/vitals-ui/styles/main.scss` — the use;
    `crates/vitals-ui/src/texts.rs` — the six group titles, RU and EN; `docs/deviations.md` — row: the startup
    section's sixth group "Other" beside the five of `docs/design/window-spec.json` `groups.sections.su`, for programs
    no rule of D5 matches, the owner's decision of 2026-12-07
  - Executor: implementer
  - Check: `cargo test -p vitals-ui --locked views::startup`, `cargo test -p vitals-ui --locked views::services`
  - Commit: `feat(ui): startup programs in groups`
- [x] **11 Updates in groups** (D3, D6)
  - Files: `crates/vitals-ui/src/views/updates.rs` — UpdateGroup and group_of by the rule of D6, the Ready rows split
    into the groups in their order, the cases of D6; `crates/vitals-ui/src/ui/updates.rs` — a card per non-empty
    group, the selection across groups, the tools card, the results, the five states;
    `crates/vitals-ui/styles/_updates.scss` — the group cards; `crates/vitals-ui/src/texts.rs` — the three group
    titles and the all-up-to-date empty text, RU and EN
  - Executor: implementer
  - Check: `cargo test -p vitals-ui --locked views::updates`
  - Commit: `feat(ui): updates in development, programs and games`
- [x] **12 Runners and Docker as cards** (D3, D13)
  - Files: `crates/vitals-ui/src/views/runners.rs` — the runner card model (pills, labels, busy) and the Docker card
    model with its empty case; `crates/vitals-ui/src/ui/runners.rs` — the runner cards, the Docker card with the
    containers by project in a table and the mode buttons, the gaming confirm in ConfirmDialog, the five states;
    `crates/vitals-ui/styles/_runners.scss` — the card grid, the inline confirm rules deleted;
    `crates/vitals-ui/src/texts.rs` — the card texts, RU and EN
  - Executor: implementer
  - Check: `cargo test -p vitals-ui --locked views::runners`
  - Commit: `feat(ui): runners and Docker as cards`
- [x] **13 Wizard cases** (D7)
  - Files: `crates/vitals-ui/src/views/optimize.rs` — WizardStage, StepMark, WizardView with their final shapes;
    next_stage, previous_stage and wizard_view as stubs with their final signatures whose body is unimplemented! naming
    every parameter; the cases of the D7 table
  - Executor: implementer
  - Risk: critical — the wizard decides when an apply under UAC can be asked for
  - Check: `cargo test -p vitals-ui --locked views::optimize`
  - Commit: `test(ui): the optimizer wizard cases`
- [x] **14 The wizard as data** (D7)
  - Files: `crates/vitals-ui/src/views/optimize.rs` — the bodies of next_stage, previous_stage and wizard_view;
    `crates/vitals-ui/src/texts.rs` — the stage titles (Profile, Check, Apply), Next, Back, Start over, the confirm
    dialog's titles and bodies for apply and revert, RU and EN
  - Executor: implementer
  - Risk: critical — the wizard decides when an apply under UAC can be asked for
  - Check: `cargo test -p vitals-ui --locked views::optimize`
  - Commit: `feat(ui): the optimizer wizard view model`
- [x] **15 The optimizer screen as a wizard** (D3, D7)
  - Files: `crates/vitals-ui/src/ui/optimize.rs` — the stage header with the marks; Profile (focus chips, machine
    line), Check (the groups and the hidden lines, Next asks the preview), Apply (the plan, the protection check, the
    apply button opening ConfirmDialog, the outcome with Restart Explorer and Start over); Back; the journal under every
    stage with Revert through ConfirmDialog; the five states; PreviewButton and the inline Preview section deleted;
    `crates/vitals-ui/styles/_optimize.scss` — the stage header and the stage panels; `crates/vitals-ui/src/texts.rs`
    — the texts nothing uses deleted, RU and EN
  - Executor: implementer
  - Risk: critical — the screen wires apply and revert under UAC to the confirm dialog
  - Check: `cargo test -p vitals-ui --locked views::optimize`
  - Commit: `feat(ui): the optimizer as a profile, check, apply wizard`
- [ ] **16 Settings in tabs** (D3, D8)
  - Files: `crates/vitals-ui/src/views/settings.rs` — SettingsTab with code, parse and label, the cases of D8;
    `crates/vitals-ui/src/ui/settings.rs` — the tab links over one group each, Appearance moved from the top of the
    page into its tab, the five states per tab; `crates/vitals-ui/styles/_settings.scss` — the tabs;
    `crates/vitals-ui/src/texts.rs` — the tab names, RU and EN
  - Executor: implementer
  - Check: `cargo test -p vitals-ui --locked views::settings`
  - Commit: `feat(ui): settings in tabs`

## Risks and questions

- **No open question.** The owner answered both of the first version: unmatched startup programs go to "Other" (D5,
  with its deviation row in step 10), and a revert confirms like an apply (D7).
- **Part 1's code may differ in a detail from its plan** (a prop's name, the exact tick, time and hit types of
  `AreaChart`). The step follows the code (D1); if part 1 lacks something this plan needs, the step stops and asks
  rather than adding a second implementation.
- **The keyword tables (D5, D6) are heuristics.** They cover the programs of the brief's PC and the common ones; an
  unmatched program lands in "Other" or "programs". A wrong group costs a misplaced row, never an action: the buttons
  are the same in every group.
- **Deletions.** The deleted code is only what the owner's picks replace (the bar chart, the two-line sensors chart,
  the latency line chart and its scaling, the meters, the inline confirms, the optimizer's single page); the 90-day
  and monthly range of errors, the treemap, the cleanup, the services and the journal stay.
- **Overview load.** Eight commands at once on opening the window; `STARTUP_OVERVIEW` reads signatures and
  `OPTIMIZE_OVERVIEW` the registry. Each tile is its own resource, so a slow one holds back only its tile; if the
  first paint feels slow in the live walk, the fix is a stagger in the window, not a new command (D4).
- **The live walk is the ship run's.** The design items of "## Acceptance" are walked by `/kit:ship` at the end
  (`kit-plan-steps scenarios`) with the CDP recipe of `docs/known-issues.md`; a finding there is a review fix within
  the 20-step cap.
