# Plan: Overview and the window frame in the dot-screen design

The work runs on `feat/overview-pixel`, made from `docs/overview-design-round`, so the PR carries the design round too. Done means
every Acceptance criterion holds. Each step is its own commit and leaves its step gates green; `kit-verify` runs once at
the end of the run. The file is deleted after the merge.

Step 1 is a session step that comes first: the session does it before it starts `/kit:ship`. Step 12 is a session step
that comes last, before the PR. Steps 2–11 are the run.

The design is the variant `pixel` of the round `overview`: `docs/design/rounds/overview/designs.mjs` (markup, texts,
states), `docs/design/rounds/overview/sheet.mjs` (`.d-pixel` and the FILLED, NARROW, WINDOW and GENERAL blocks),
`docs/design/rounds/overview/facts.mjs` (icons and sample facts). Two settings differ from the defaults: the picture of
the verdict is the disk usage (`proof: usage`) and h1 is 30 px. The Russian wording of the design is the source of the
`RU` texts; this file gives the English ones.

## Acceptance

- On Overview the verdict stands first at full width: the eyebrow, the cause as h1, one sentence, one main button and the gain on the left, the disk usage bar with its legend on a dark panel on the right. Below stand "What to do" (at most three rows) beside "The rest of the system" (the 30-day failure strip and the fact rows), then four equal reading tiles: CPU temperature, GPU temperature, memory, network. Oracle: design — variant `pixel` with `proof: usage`, route `/`; walked in the running Tauri window over CDP (step 12), not in a browser: without the core the route shows only its error state
- At 1280x800 Overview fits with no scroll in the ready state, in the dark and the light theme, in Russian and English; at 720x520 it is one column with the readings two by two, scrolls down, and nothing is cut or scrolls sideways. Oracle: design — the WINDOW and NARROW blocks of `docs/design/rounds/overview/sheet.mjs`, route `/`
- The menu shows a value beside each section, an inverted pill on the current one and a coral badge on a section that needs attention; a card shows the uptime, the time of the last check and "Check again"; Settings is at the bottom. Values and badges are absent while the first answer loads. Oracle: design — the frame of variant `pixel`, state `loading`, route `/`
- Overview has six states: loading (still bones), first start, partial (a failed part keeps the others and offers a retry), error, ready and calm, ready and alarmed. A failed refresh keeps the last answer on the screen under a banner. Oracle: design — `STATE` of `docs/design/rounds/overview/designs.mjs`, route `/`
- The shares of the disk always sum to the volume. For a volume of 500 with 40 free, a home on the same drive with tiles DevTools 60, CodeProjects 80, PackageCaches 30, DocumentsMedia 70, Other outside AppData 10, System 20, Other inside AppData 30, and safe candidates PnpmStore 10 (in home), UserTemp 6 (in home), WindowsTemp 5 (outside home, upper bound) and DockerDangling 50 (no path), the shares are: can be freed 21 ("up to"), code and tools 160, your files 80, Windows and programs 199, free 40. Oracle: formula — used = total - free; reclaim = safe candidates with a path on the volume; code = dev tiles - code candidates in home; files = documents + other outside AppData; system = used - reclaim - code - files; clamped in the order reclaim, code, files
- Without a saved scan the bar shows only used and free, with a hint and a link to Disks; Overview never starts a scan. Oracle: spec — D2, the owner's decision of 2026-12-28
- A dot chart has 24 columns for the last two hours, one per five-minute sample; samples 301 s apart leave no false gap, a missing sample is an empty column, and 43 of a top of 85 lights 4 of the 8 rows. Oracle: formula — D4: slot = 23 - floor((now - newest) / 300) - round((newest - time) / 300); lit = clamp(round(value / top * 8), 1, 8)
- No text or status in the window is yellow or amber; every status carries its word, and a danger differs from a warning by its hue, its filled pill and its word. Oracle: spec — D5, the owner's decision of 2026-12-28
- Every text token reaches 4.5:1 and every ui token 3:1 on its surfaces in both themes: #1a0d08 on #ff7a5c gives 7.41, #0b1a10 on #6fdc9c gives 10.6. Oracle: formula — the WCAG contrast ratio, `design/contrast-text` and `design/contrast-ui` of `.claude/rules/ui.md` section 6
- The verdict is alarmed by a failure of the last 7 days and calm with older ones only; heavy startup programs never alarm it; a graphics card at 84 °C reads "hot" on its tile and leaves the verdict calm, at 90 °C it alarms it. Oracle: spec — D10, the owner's decision of 2026-12-28
- No button of Overview changes the system: each one opens a section, or reads the overview again. Oracle: spec — the owner's constraint of 2026-12-28; the preview and the confirmation stay in the sections
- The other pages keep their structure, sizes and row height, and take the new font, grounds, radii and status colours. Oracle: spec — D1, the owner's decision of 2026-12-28
- The exe is at most 9 MiB, the installer 4 MiB, the .wasm 2 MiB; a cold start takes at most 400 ms and the idle cost stays within 120 MB and 0.1 % CPU. Oracle: spec — the budgets of `docs/perf-baseline.md`

## Decisions and trade-offs

The owner decided D1–D4 and D10 on 2026-12-28; the rest are the planner's, open to a review.

- **D1 The foundation changes everywhere, the layout only on Overview and the frame.** Font, grounds, radii and status colours change through tokens. The font sizes and the 36 px table rows of the other pages stay: the new sizes (30, 16, 13) and the 40 px menu row are new tokens that only Overview and the frame use. The accent stays the Windows blue. This changes the canon, so step 1 rewrites it.
- **D2 Disk usage comes from what exists.** The last saved home scan plus the volume totals; no new scan. The formula is in Acceptance and lives in `vitals-core`, pure. Details: (a) a home on another volume adds nothing to code and files; (b) Docker candidates have no path and are left out, as pruning does not shrink the VHDX; (c) "Windows and programs" is the remainder, so it absorbs the drift between the scan and today's free space, temp folders and AppData, and the sum always holds; (d) past the 80th tile the scan folds small tiles per category and loses their path, so a folded Other tile counts as files: a small, accepted error; (e) the scan date stands beside the bar; (f) a scan that cannot be read is logged and gives `usage: None`, and the disks part still answers.
- **D3 Fonts.** Onest Variable for text, Handjet Variable for the big digits, both OFL, download approved. Golos Text and Unbounded are deleted (approved); JetBrains Mono stays for the monospace family. The Handjet file is Latin only, so units and words beside the digits are set in Onest.
- **D4 Two hours in 24 columns.** One column per five-minute sample, labelled "for 2 hours". No polling and no live read. Slots are counted from the newest sample, not from the clock: a collector that drifts by a second would otherwise leave false gaps. Tops: CPU 85 and GPU 80 °C (`CPU_WARM_C`, `GPU_WARM_C`), load and memory 100 %, network max(20 ms, the highest of the series).
- **D5 A warning is coral, a danger is crimson and filled.** warn: a coral soft pill. danger: its own hue (#ff5f6d dark, #a3123f light) and a filled pill with `on-accent` text. The verdict block uses the alarm coral for both; its eyebrow says "Needs attention" or "Problem". Alternative: one colour for both, rejected, because Sensors, Network and Updates show both side by side.
- **D6 One answer for the frame and the page.** A store in context, `overview_store.rs`, provided once in `App` like `PreferencesStore`. It replaces the title bar's `health_overview` call and the menu's `runners_present` call. The frame asks once at start; the page asks when it opens and on "Check again"; one call runs at a time and a second ask joins it. The card shows the clock time of the check, because nothing polls. The `runners_present` command stays registered, so no permission changes.
- **D7 The core judges, the view model decides, the component draws.** The tones change only as D10 says. Memory has no threshold in the core, so its tile says "of N GB" and claims no norm.
- **D8 Nothing invented.** The cause is the first item of the core's attention list. "Everything else works normally" appears only when that item is the only one and no part failed. "What to do" lists the attention parts in the core's order, then heavy startup programs, updates and settings to apply, then the space that can be freed; the first three. No row for what nothing measured.
- **D9 Charts and the usage bar are SVG.** The CSP `style-src 'self'` blocks inline `style`, so widths are attributes of `rect`, and the dots are two `path` elements (lit and off), not 192 nodes. Each has an accessible label with its numbers.
- **D10 The verdict is alarmed by what is wrong now.** Errors: danger with a crash today (as now), a warning with any crash-like event in the last 7 days, today included, ok with older ones, which stay in the 30-day strip. Startup: heavy programs are `Todo`, a row of "What to do", never an attention. Sensors: the CPU tone as now (85, 95); the GPU has its own tone for its tile (80, 90) and raises the part only from 90 °C, as a danger. When a card is hot and the verdict calm, the sentence of the verdict names it in place of "everything works normally". Alternatives: the old rules (one failure in 30 days or one heavy program, coral almost always, against the chosen design), rejected by the owner.

**Out of scope:** the layouts of the other pages, live polling, NVML, the update check, splitting the Sensors and Disks views, scanning the whole disk, any threshold beyond D10, the Telegram alerts and their rules.

## Steps

- [x] **1 Record the pick and change the canon** (D1, D3, D5)
  - Files: `docs/design/rounds.json` — design: "pixel" on the round overview, the status stays open;
    `docs/design/window-spec.json` — one top-level note: which picks of 2026-12-07 the round overrides (style ground,
    status colours, font, density of Overview and the menu), with the date; the picks themselves stay as history;
    `CLAUDE.md` — the "Theme and language" bullet only: deep neutral grounds, Windows blue accent, Onest, coral and green
    status; `.claude/rules/ui.md` — section 1: rows for overview_store.rs, views/dots.rs, views/readings.rs,
    views/usage.rs, views/advice.rs; section 3: colour (no yellow, D5), shape (radius 20, controls 22, inner 14), type
    (Onest, Handjet digits, the sizes that only Overview uses), frame (value, badge, card); section 4: a row for the dot
    chart, and the pill row says danger is filled; `docs/deviations.md` — the tokens row: the grounds and status colours
    leave Fluent by the owner's pick of 2026-12-28
  - Executor: session — the canon changes only by the owner's word, and that word is in the session, not in this file
  - After: none
  - Check: `cargo test -p xtask --locked`, then read the diff of `CLAUDE.md` and `.claude/rules/ui.md` against D1, D3 and
    D5
  - Commit: `docs(design): record the pixel pick and change the canon`
- [x] **2 The disk shares and the two-hour series, with tests** (D2, D4)
  - Files: `crates/vitals-ipc/src/overview.rs` — add the types only, not yet used by Overview:
    DiskUsage { system_bytes, code_bytes, files_bytes, reclaim_bytes: u64, is_upper_bound: bool, scanned_at: i64 } and
    Trend { slots: Vec<Option<f64>> }, camelCase, with doc comments; `crates/vitals-core/src/usage.rs` — create:
    pub fn usage_of(letter: &str, total: u64, free: u64, scan: &ScanResult) -> DiskUsage by the formula of Acceptance,
    letters compared without case, all arithmetic saturating; code candidates are PnpmStore, NpmCache, NextCache and Turbo,
    taken off code only when their path is in the home; tests: the example of Acceptance, a home on another volume, a
    scan larger than the used space (the shares still sum), a Review candidate and one without a path left out,
    is_upper_bound only from a counted candidate; `crates/vitals-core/src/trend.rs` — create:
    pub const TREND_SLOTS: usize = 24, pub const TREND_SECONDS: i64 = 7200 and
    pub fn trend_of(samples: impl IntoIterator<Item = (i64, Option<f64>)>, now: i64) -> Trend (D4; the last sample of a
    slot wins, a time after now or before slot 0 is skipped); tests: 24 samples 301 s apart fill 24 slots, one missing
    sample leaves one None, a newest sample 700 s old leaves the last two slots empty, no samples give 24 None;
    `crates/vitals-core/src/lib.rs` — pub mod trend; pub mod usage;
  - Executor: implementer
  - After: none
  - Check: `cargo test -p vitals-core --locked usage::`, `cargo test -p vitals-core --locked trend::`
  - Commit: `test(core): add the disk shares and the two-hour series`
- [x] **3 The overview answer carries what the design shows** (D2, D4, D7, D10)
  - Files: `crates/vitals-ipc/src/overview.rs` — Overview gains checked_at: i64 and uptime_seconds: u64;
    ErrorsPart gains strip: Vec<Option<u32>> (30 days, oldest first, None for a day with no row) and recent: u32 (the
    crash-like events of the last 7 days), and loses Copy;
    SystemVolume gains total_bytes; DisksPart gains is_low: bool (free space under the limit is a reason of the
    tone) and usage: Option<DiskUsage>; SensorsPart gains cpu_tone, gpu_tone: Option<Tone>,
    ram_total_bytes: Option<u64> and the trends cpu_temp, cpu_load, gpu_temp, ram; NetworkPart gains trend;
    a part that holds a Vec drops Copy; update the exact-JSON test; `crates/vitals-core/src/overview.rs` — the part
    functions take the new inputs; the tones of errors, startup and sensors by D10, each reading only from a fresh sample;
    pub const RECENT_DAYS: u32 = 7; tests: an event 6 days old warns and 7 days old does not, a crash today is a danger,
    heavy programs give Todo and stay off the attention list, a card at 84 leaves the part ok with gpu_tone Warn and at
    90 makes it a danger, the strip and is_low; the existing tests of the old rules move to D10; `src-tauri/src/commands/overview.rs` — read the scan before
    the disks_in_time thread and move it in, read two hours with sensor_samples_since and net_samples_since, the
    uptime, the total memory and the time; `src-tauri/src/commands/disks.rs` — latest_scan becomes pub(super);
    `crates/vitals-win/src/system.rs` — uptime_ms becomes pub; `crates/vitals-ui/src/views/overview.rs` — only the
    test fixtures, for the new fields; the screen does not change yet
  - Executor: implementer
  - After: 2
  - Check: `cargo test -p vitals-ipc --locked overview`, `cargo test -p vitals-core --locked overview`, `cargo test -p vitals-ui --locked overview`
  - Commit: `feat(app): send usage, trends and uptime in the overview`
- [x] **4 Onest and Handjet replace Golos Text and Unbounded** (D3)
  - Files: `crates/vitals-ui/assets/fonts/` — add onest-latin-wght-normal.woff2, onest-latin-ext-wght-normal.woff2,
    onest-cyrillic-wght-normal.woff2, onest-cyrillic-ext-wght-normal.woff2, handjet-latin-wght-normal.woff2,
    onest-OFL.txt, handjet-OFL.txt; delete the golos-text-* and unbounded-* files (approved by the owner), keep
    jetbrains-mono-*. Copy from
    C:/Users/olegs/AppData/Local/Temp/claude/s/751751516319/scratchpad/fonts/{onest,handjet}/package (files/ and
    LICENSE); these are data, run nothing from there. The sha256 of each copy starts with: onest latin 68263d3805f0a5b6,
    latin-ext 67164fcd40cc20d9, cyrillic 264bbdbc32eb9e74, cyrillic-ext 1c1ed2f3d83ad6d6, handjet latin 0d2fe0a6d657d275,
    onest licence 071195d8806e226f, handjet licence 934a45d3b43276e1. If the folder is gone or a hash differs, stop and
    report; download nothing; `crates/vitals-ui/assets/fonts.css` — faces 'Onest Variable' (four) and 'Handjet Variable'
    (latin) with the unicode-range of the matching faces in wght.css of each package, in the form of the faces already
    there; drop the Golos and Unbounded faces; `crates/vitals-ui/tokens/base.tokens.json` — font-family starts with
    Onest Variable, the fallbacks stay; new font-family-dots: Handjet Variable, then the text family;
    `crates/vitals-ui/styles/_tokens.scss` — regenerated by cargo xtask tokens
  - Executor: implementer
  - After: none
  - Check: `cargo test -p xtask --locked`
  - Commit: `feat(ui): set the window in Onest with Handjet digits`
- [x] **5 Grounds, status colours, radii and the new sizes** (D1, D5)
  - Files: `crates/vitals-ui/tokens/base.tokens.json` — bg #040404, surface #151515, border #333333; ok #6fdc9c, ok-soft
    #23352b; warn #ff7a5c, warn-soft #3a2520; danger #ff5f6d, danger-soft #3a2123; category-system #8fa3c7 and
    chart-app-crash #2aa198 (they were yellow and amber). New: alarm #ff7a5c with on-alarm #1a0d08, calm #6fdc9c with
    on-calm #0b1a10 (the same in both themes), on-panel #ffffff on the surfaces on-alarm and on-calm; hue-cpu #6fb9ff,
    hue-gpu #bd9dff, hue-memory #ff9bd0, hue-network #5cdccb (role text, surface surface); usage-system #a99c96,
    usage-code #837670, usage-files #635651, usage-reclaim #ffffff, usage-free #40332e (no role: the legend carries word
    and value); radius control 22, inner 14; space card 20; font sizes verdict 30 (line height 1.2), heading 16 (1.25),
    small 13 (1.5385), dots 60 (one line, 0.9); size nav-row 40; width overview 1440. on-accent also lists danger as
    a surface; `crates/vitals-ui/tokens/light.tokens.json` — bg #e6e6e6, surface #ffffff, border #dcdcdc, border-control
    #767676 (#8a8a8a gives 2.77 on the new ground); ok #1a6b43 / #e1ece7; warn #b0391b / #f5e5e1; danger #a3123f /
    #f3e0e6; chart-app-crash #0a6b62; hue-cpu #0f62ac, hue-gpu #6d3fc4, hue-memory #a02a74, hue-network #0a6b62;
    `crates/vitals-ui/styles/_tokens.scss` — regenerated; `crates/vitals-ui/styles/_base.scss` — buttons take
    --radius-control; `crates/vitals-ui/styles/_components.scss` — the danger .tag is filled (danger with
    on-accent), the .tag line height is the label one, inputs and banners take --radius-inner;
    `crates/vitals-ui/styles/_layout.scss` — the menu row takes --radius-inner
  - Executor: implementer
  - After: 4
  - Check: `cargo test -p xtask --locked`
  - Commit: `feat(ui): deepen the grounds and drop yellow from the status`
- [x] **6 The dot chart, with tests** (D4, D9)
  - Files: `crates/vitals-ui/src/views/dots.rs` — create: DotsView { width, height, lit: String, off: String,
    label: String } and a pure function from a Trend, its top and its label texts; 8 rows, 8x8 squares with rx 2 in a
    10x10 cell, lit from the bottom, an empty slot has no lit and no off squares; the label gives lowest, highest and now,
    or says there are no readings; tests: 43 of 85 lights 4 rows, 0 lights 1, above the top lights 8, a gap is empty, all
    empty; `crates/vitals-ui/src/views/mod.rs` — declare the module; `crates/vitals-ui/src/ui/chart.rs` — DotsFigure beside
    AreaChartFigure: an SVG with role="img", the label and two paths; `crates/vitals-ui/src/ui/icons.rs` — Chip,
    Card and Memory from ICONS of docs/design/rounds/overview/facts.mjs, added to Icon::ALL and its length;
    `crates/vitals-ui/styles/_chart.scss` — the dots take currentColor, the off ones a muted mix; no animation
  - Executor: implementer
  - After: 5
  - Check: `cargo test -p vitals-ui --locked dots`, `cargo test -p vitals-ui --locked icons`
  - Commit: `test(ui): add the dot chart of the last two hours`
- [x] **7 One overview answer for the page and the frame, with tests** (D6)
  - Files: `crates/vitals-ui/src/overview_store.rs` — create, on the pattern of preferences.rs (provide(), get()): a
    pure state (the last answer, the error of the last call, is_reading) with tested transitions: a start while reading
    changes nothing, a success clears the error, a failure keeps the last answer; the signal wrapper calls overview and
    writes with try_set; `crates/vitals-ui/src/lib.rs` — declare the module; `crates/vitals-ui/src/ui/mod.rs` —
    provide the store in App, above both layouts; `crates/vitals-ui/src/ui/overview.rs` — read the store in place of its
    own LocalResource, ask on open and on refresh; `crates/vitals-ui/src/ui/titlebar.rs` — the streak from the store,
    the HEALTH_OVERVIEW call goes; `crates/vitals-ui/src/ui/layout.rs` — ask once at start; Runners is hidden while
    runners is None and before the first answer; the RUNNERS_PRESENT call goes; `crates/vitals-ui/src/views/shell.rs`
    — title_status takes Option<&ErrorsPart>; its tests move to that type with the same expected words
  - Executor: implementer
  - After: 3
  - Check: `cargo test -p vitals-ui --locked overview_store`, `cargo test -p vitals-ui --locked shell`
  - Commit: `test(ui): share one overview answer with the frame`
- [x] **8 The menu with values, badges and the PC card** (D6, D8)
  - Files: `crates/vitals-ui/src/views/shell.rs` — nav_value(&Overview, Module, Locale) -> Option<String> (Errors:
    events in 30 days; Disks: free space; Runners: "2/3"; Sensors: CPU temperature, or load; Startup: heavy programs;
    Updates: waiting; Network: ms; Optimize: to apply; a failed part or nothing to count gives None),
    needs_attention(&Overview, Module) -> bool, and pc_card(&Overview, Locale): uptime in days and hours ("Up for 3 d
    4 h", minutes under an hour) and "Checked at 14:05"; tests for each in both languages;
    `crates/vitals-ui/src/ui/layout.rs` — draw them; the badge has a visually hidden word; "Check again" is a button,
    disabled while reading; Settings stays last; `crates/vitals-ui/src/texts.rs` — the texts of the card and the badge;
    `crates/vitals-ui/styles/_layout.scss` — the frame of .d-pixel: rows 40 px, gap 2, the current row inverted (text
    colour as ground, ground colour as text), the badge alarm on on-alarm, the card radius 14 and padding 12, the sidebar
    overflow-y: auto; content padding 4 / 16 / 16; under 720 px the menu stays above the content as today
  - Executor: implementer
  - After: 5, 7
  - Check: `cargo test -p vitals-ui --locked shell`
  - Commit: `feat(ui): show values, badges and the PC card in the menu`
- [x] **9 The reading tiles and the disk bar as data, with tests** (D2, D4, D7, D9)
  - Files: `crates/vitals-ui/src/views/readings.rs` — create: four tiles from Overview, each with icon, title, digits,
    unit, status line with its tone, and DotsView; CPU temperature "normal, up to 85", without a temperature the CPU
    load under its own title; GPU "normal, up to 80"; at or over the limit "hot"; memory "of 64 GB" with no tone; network
    "normal, no loss", "loses 4 %", "no reply"; a failed part or no fresh sample is a tile that says so;
    `crates/vitals-ui/src/views/usage.rs` — create: the bar (x and width of each share out of 1000, gap 2, a share of
    zero left out, one above zero at least 4 wide with the excess taken from the widest) and the legend with word and
    value, "up to" on an upper bound, the scan date; without usage used and free with the hint to scan; without a volume
    None; `crates/vitals-ui/src/views/mod.rs` — both modules; `crates/vitals-ui/src/format.rs` — a number apart from its
    unit, for the dot digits; `crates/vitals-ui/src/texts.rs` — their texts. Tests for every case named here, in both
    languages
  - Executor: implementer
  - After: 3, 6, 8
  - Check: `cargo test -p vitals-ui --locked readings`, `cargo test -p vitals-ui --locked usage`, `cargo test -p vitals-ui --locked format`
  - Commit: `test(ui): add the reading tiles and the disk bar`
- [x] **10 The verdict and what to do as data, with tests** (D5, D8)
  - Files: `crates/vitals-ui/src/views/advice.rs` — create: verdict_of (mood alarm, calm or neutral; eyebrow; headline;
    sentence; action; gain; D10) and todo_of (at most three rows: gain, title, note, button and the section it opens).
    Headlines: Errors "A failure today" or "3 failures in 7 days"; Disks "Drive C is low on space" with is_low, else "A
    drive needs attention"; Runners "1 of 3 runners does not answer"; Sensors "The CPU is hot" or "The graphics card is
    hot", from cpu_tone and gpu_tone; Network "The internet does not
    reply" or "The line loses 4 % of packets"; calm "All is well". The action opens the section of the cause; in the calm
    mood it is "Check again". A failed part with no attention gives the neutral mood and "Not everything answered". The
    gain line stands only when the cause is the disk and there is space to free. First start (no history, no sensor or
    network sample, no attention) is its own value: "Vitals is collecting its first readings". Tests: each cause, two
    causes (no "everything else works normally"), a failed part, the calm mood, first start, heavy startup as a row and never a cause, a hot card in the calm mood, the order and the cap of
    three, no row for a failed part, plurals in both languages; `crates/vitals-ui/src/views/mod.rs` — the module;
    `crates/vitals-ui/src/texts.rs` — its texts
  - Executor: implementer
  - After: 9
  - Check: `cargo test -p vitals-ui --locked advice`
  - Commit: `test(ui): add the verdict and the list of what to do`
- [ ] **11 The new Overview page** (D1, D8, D9)
  - Files: `crates/vitals-ui/src/views/overview.rs` — the screen value becomes loading, error, first start or ready (the
    verdict, usage, to-do, rest, readings, the failed parts and the error of a refresh); the rest block: the strip with
    "Failures in 30 days: N" and the date of the last one, the fact rows of Runners, Startup, Updates and Optimize; the
    old tiles, Board, Verdict and their tests go, the tests of the states and of the failed parts move to the new
    value; `crates/vitals-ui/src/ui/overview.rs` — draw it: the verdict with the usage bar as SVG rects, to-do beside
    rest, four readings with DotsFigure, bones in the shape of the page, Failure with a retry over what stands; the
    buttons of the rows are links to the sections; `crates/vitals-ui/src/texts.rs` — drop the texts nothing uses;
    `crates/vitals-ui/styles/_overview.scss` — the grids of .d-pixel: verdict minmax(0,1fr) minmax(0,330px), to-do and
    rest 1.55fr / 1fr, four readings, gap 12, padding 16/20, the inner panel radius 14, the bar 28 px, to-do rows
    72px 1fr auto, rest rows 32 px, the strip of 30 bars; under 1080 px one column with the readings two by two; full
    height at 1280x800; `crates/vitals-ui/styles/_components.scss` — only if the bones or the page width need it
  - Executor: implementer
  - After: 10
  - Check: `cargo test -p vitals-ui --locked overview`, `cargo test -p vitals-ui --locked advice`
  - Commit: `feat(ui): rebuild the overview around the verdict`
- [ ] **12 Walk the window, measure it, fit the styles**
  - Files: `crates/vitals-ui/styles/_overview.scss` — what the walk shows; `crates/vitals-ui/styles/_layout.scss` — the
    same; `docs/perf-baseline.md` — a section "Overview in the dot-screen design" with the sizes, start and idle cost
  - Executor: session — the panel runs on the owner's real database and Telegram, and the look is judged by eye
  - Check: `cargo test -p xtask --locked`, then `cargo tauri dev` with the CDP recipe of `docs/known-issues.md` (its
    config lines are taken out before the commit). Walk `/` at 1280x800 and 720x520, dark and light, Russian and English,
    against the variant `pixel`; the loading, first start, partial, error, calm and alarmed states (those the PC does not
    show come from an answer replaced over CDP, never from its database); every button; the keyboard focus; then each other
    page in both themes for the font, grounds, pills and a danger beside a warning. Then `cargo tauri build`, `cargo xtask
    budgets` and `scripts/measure.ps1`. What could not be seen is named as unchecked in the PR
  - Commit: `docs(perf): measure the overview in the dot-screen design`

## After the merge

- Set `status: "applied"` with the PR number on the round `overview` in `docs/design/rounds.json` (the number exists only
  once the PR does), delete this plan, update the note in `docs/plans/2026-12-07-roadmap.md` and republish the tracker.

## Risks and questions

- **The accent stays the Windows blue (D1).** The design shows no accent of its own, and the owner's list of what changes
  does not name it.
- **The branch name has no issue number.** `kit-verify --branch` accepts only `<type>/<issue>-<slug>`, and no open issue
  covers this work. The header therefore has no Branch line, as in the last plan (`feat/overview-verdict`, PR #62), and the
  session makes the branch by hand. The other way is an issue and `feat/<issue>-overview-pixel`.
- The fonts wait in the session's temporary folder. If it is cleared before step 4, the approved download from
  registry.npmjs.org is repeated by the session.
- The new grounds were checked by contrast for the tokens, not by eye for the treemap and the charts of the other pages;
  step 12 looks at them.
