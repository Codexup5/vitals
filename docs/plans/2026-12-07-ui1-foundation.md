# Plan: UI-1 part 1 — the foundation of the new window: Windows tokens, the three-state theme, the own title bar, the shell, the shared components and the full tray menu

Branch `feat/34-window-redesign`. Done means every Acceptance criterion holds. Each step is its own commit, and its step
gates are green after it, except a test step, whose tests may stay red until the next step; `kit-verify` runs once at
the end of the run. A step is a coherent chunk of work — one behaviour with every file it needs, not one file — and a
plan has at most 20 steps. The file is deleted after the merge.

Issue #34, UI-1 of v0.2. The picks are `docs/design/window-spec.json` (canvas
https://claude.ai/artifact/XNeu6V3nrvxeFsMKD9GKxH), the decisions are the intake of 2026-12-07
(`.claude/logs/intake/c3535b33-7995-4352-b582-3b28d61e1ab7.md`, "Decisions (grill)"). This is part 1 of two plans on
one branch and one PR; part 2, `docs/plans/2026-12-07-ui1-sections.md`, builds the ten section layouts and the overview
content on what this part leaves and runs after it.

## Acceptance

- The five gates of `CLAUDE.md` are green on the branch: `cargo fmt --all -- --check`, `cargo xtask check`, both
  clippy runs, `cargo test --workspace --locked`; every new interface text has a RU and an EN value in
  `crates/vitals-ui/src/texts.rs`. Oracle: spec — `CLAUDE.md`, the gate block and "Texts are ru and en"
- `cargo xtask check` judges two theme contexts named `dark` and `light` plus the coarse pointer layer, with no
  violation; the accent is `#4cc2ff` in dark and `#0067c0` in light, the surfaces are Windows 11 neutral grays, tiles
  have radius 20 px and a shadow and no border, rows are 36 px, readings 24 px, the type scale is 12/14/24 px in Golos
  Text with tabular figures, motion is 150 ms, the touch target 32 px and 44 px under a coarse pointer. Oracle: spec —
  `docs/design/window-spec.json` groups base, color and type, and the intake decision "Accent"
- With nothing stored the window follows the Windows app mode, and switching Windows between dark and light flips the
  open window without a reload; a pick of Dark or Light in Settings is kept over a restart; a stored v0.1 value
  `{"theme":"dark"}` or `{"theme":"light"}` still reads as that theme. Oracle: spec — intake decision "Theme"
- `src-tauri/capabilities/default.json` grants exactly `core:default`, `core:window:allow-minimize`,
  `core:window:allow-toggle-maximize`, `core:window:allow-close` and `core:window:allow-start-dragging`, nothing
  broader. Oracle: spec — intake decision "Title bar" and `.claude/rules/rust.md` §1 ("nothing broader than the command
  needs"); the list is in this plan text
- The window has no native frame: the own title bar shows the brand, the name and the status pill, dragging it moves
  the window, a double click maximizes and restores, the three buttons minimize, maximize/restore and close; the close
  button ends the window while the tray icon stays and the collector keeps running, and "Open" in the tray builds the
  window again. Oracle: spec — intake decisions "Close" and "Title bar"
- The tray menu is: disabled reading rows, a separator, a "Sections" submenu (Overview and the nine sections of the
  sidebar), a separator, Open, Quit; the rows are refreshed after every collector pass, a reading with no fresh data is
  left out, and a section item opens the window on that route whether the window was closed or open. For the readings
  CPU 61.4 °C and 23 % load, GPU 41.6 °C, internet latency 26.2 ms, 14 days without crashes, 207.6 GB free on C:,
  runners 5 of 5 online the RU rows are `Процессор: 61 °C, загрузка 23 %`, `Видеокарта: 42 °C`, `Сеть: 26 мс`,
  `14 дней без падений`, `C: 207,6 ГБ свободно`, `Раннеры: 5 из 5 в сети` and the EN rows `CPU: 61 °C, load 23 %`,
  `GPU: 42 °C`, `Network: 26 ms`, `14 days without crashes`, `C: 207.6 GB free`, `Runners: 5 of 5 online`; a probe
  with no answer reads `Сеть: нет ответа` / `Network: no answer`. Oracle: fixture — the values and strings in this
  plan text, intake decision "Tray"
- Live in `cargo tauri dev` over CDP (the recipe of `docs/known-issues.md`: a temporary
  `"additionalBrowserArgs": "--remote-debugging-port=9222"` on the window and `WEBVIEW2_USER_DATA_FOLDER=<scratch>`,
  the line reverted before any commit), at 1280×800 and at 720×800, in dark and in light: the window opens on `/`
  (Overview, the first sidebar item, active); the sidebar is 232 px wide with a line icon and a label per item and
  Settings at its foot, and holds no language or theme switch; click every sidebar item in turn and see its route
  render under the title bar with no horizontal scroll of the shell; open `/settings` and switch the language and the
  theme between System, Dark and Light there; on `/errors` the tables are zebra with 36 px rows and the cards are soft
  tiles. Screenshots of each route in both themes at both widths go into the PR. Oracle: design —
  `docs/design/window-spec.json` (base, color, type, components) and canvas
  https://claude.ai/artifact/XNeu6V3nrvxeFsMKD9GKxH, routes `/`, `/errors`, `/disks`, `/runners`, `/sensors`,
  `/startup`, `/updates`, `/network`, `/optimize`, `/settings`
- Opened in a plain browser at http://127.0.0.1:3000/errors while `cargo tauri dev` runs (no core there, every call
  fails as unavailable), each failed block shows the top banner — an alert icon, what happened, a Retry button — and
  the blocks that did load stay. Oracle: design — `docs/design/window-spec.json` components.error "banner"
- `.claude/rules/ui.md` describes the Windows palette, the theme states, the title bar and the shared components;
  `CLAUDE.md`, `README.md` and the doc comment of `preferences.rs` no longer name Mocha or Latte; `docs/deviations.md`
  has the rows of the Windows palette and of the given-up Snap Layouts flyout. Oracle: spec — intake, "Approved canon
  edits land here" and decision "Title bar"

## Decisions and trade-offs

- **D1 Token names stay, values change.** The SCSS of the sections (part 2 rewrites it) keeps compiling on the same
  `--color-*`, `--space-*`, `--font-size-*` names; only `font-family-display` (Unbounded) is dropped, and numbers use
  the tabular figures of Golos instead of the mono family. `font-family-mono` stays for code only (the status line
  command in Settings). Renaming every token would touch every section file twice, once here and once in part 2
  (KISS). The layers are renamed to `dark` (`base.tokens.json`) and `light` (`light.tokens.json` replaces
  `latte.tokens.json`); `config.json` takes any theme name, so `xtask` needs no change for that.
- **D2 `xtask` learns three DTCG forms: `duration`, `shadow` and a colour with `alpha`.** Motion (150 ms) and the tile
  shadow are tokens like every other value; without them the SCSS would hold raw `150ms` and shadow colours, and the
  style lint refuses a raw colour. The rules and their bars do not change: a shadow has no role, so the contrast rules
  skip it. Alternative: a colour token with an 8-digit hex and the shadow geometry in a mixin — rejected, the geometry
  would differ per theme (dark tiles need a stronger shadow) and the mixin would hold raw lengths.
- **D3 Theme is `System | Dark | Light`, stored as `"system"`, `"dark"`, `"light"`.** `System` is the default and is
  resolved by `matchMedia('(prefers-color-scheme: dark)')`; its `onchange` re-applies `data-theme` while the stored
  pick is `System`. The `<html>` attribute stays `dark`/`light`, so the token layers and every SCSS rule are
  unchanged. A v0.1 value reads as itself, an unknown one as `System`.
- **D4 One JS bridge.** `crates/vitals-ui/src/ipc.rs` already holds the only `window.__TAURI__` access; the window
  controls (`getCurrentWindow().minimize()`, `toggleMaximize()`, `close()`, `isMaximized()`) and the event listener
  (`__TAURI__.event.listen`) join it, each with a native no-op twin so `cargo test` compiles. No `@tauri-apps` JS, no
  new crate.
- **D5 Close goes through Tauri's own close.** The button calls `close()`, which raises `CloseRequested` and destroys
  the window as the native button did; the last window gone, `RunEvent::ExitRequested { code: None }` is prevented in
  `src-tauri/src/lib.rs` as today, so the panel stays in the tray and the collector runs on. No `destroy` permission,
  no new window event handler.
- **D6 The sections are one list in the contract.** `vitals-ipc` gets `Section` (Overview, the eight modules,
  Settings: `id()`, `path()`, `parse()`) and the event name `event::NAVIGATE` (payload: the section id). The tray menu
  iterates `Section::ALL`; the window navigates only to a parsed section. A test in `modules.rs` pins every module
  section to a `Module`, so a section the router does not know fails `cargo test`.
- **D7 The tray opens a section two ways.** An open window gets `emit_to(MAIN_WINDOW, NAVIGATE, id)` after
  `show`/`focus`, and the router moves without a reload; a closed window is built from a clone of its config whose
  `url` is `WebviewUrl::App(<section path>)`, so it loads on that route (Tauri and Trunk both serve `index.html` for an
  unknown path). Building first and emitting after the load would race the WebAssembly start.
- **D8 The tray rows are rebuilt, not edited.** After each collector pass the core reads the fresh readings (the
  summary, the last sensor sample and the last network sample of the last 15 minutes, the runners of the last alerts
  check — the sources of `vitals.exe --status`), formats them with a pure `tray::reading_rows` and sets a new menu. A
  reading without fresh data is left out, as the tooltip does. The sections go into a submenu: ten links flat under six
  readings would make a menu of 20 rows.
- **D9 The new components live where every screen reaches them.** `ui/widgets.rs` (banner, pill, skeleton, empty
  state, confirm dialog), `ui/icons.rs` and `ui/chart.rs` become `pub mod`s of `ui`, so a component part 2 has not
  adopted yet is not dead code. `Failure` keeps its signature and becomes the top banner, so every failed block of
  every screen switches at once; `Tag` keeps its name and becomes the filled pill. The confirm dialog is a native
  `<dialog>` opened with `showModal()`: the dimmed backdrop, the focus trap and Escape come with it.
- **D10 The area chart is a view model plus a component.** `views/chart.rs` computes the paths (a line and its closed
  area down to the baseline, one pair per unbroken stretch) and is tested natively; `ui/chart.rs` draws them. The line
  charts of sensors and network keep their own types until part 2 moves them onto it.
- **D11 Language and theme move to Settings now.** A new `ui/appearance.rs` (language, then System/Dark/Light as a
  pressed-button group, the existing `.toggles` pattern) renders at the top of the Settings page; the sidebar keeps
  navigation only. Part 2 places `<Appearance/>` into its first Settings tab.
- **D12 The title bar status is the crash streak.** A pill from the summary of `health_overview` (one day asked):
  "N days without crashes" in the ok tone, "Crash today" in the danger tone at 0, nothing while unknown. No new
  command: stage C restructures the IPC.

**Out of scope:** the section layouts and the overview content (part 2), migrating the sections onto the skeleton,
empty, dialog and chart components (part 2), the live system accent, the IPC restructure (stage C), the Snap Layouts
flyout, deleting the now unused Unbounded font files.

## Steps

- [x] **1 Sections and the navigate event in the contract** (D6)
  - Files: `crates/vitals-ipc/src/lib.rs` — pub enum Section { Overview, Errors, Disks, Runners, Sensors, Startup,
    Updates, Network, Optimize, Settings } with ALL in sidebar order (the order of Module::ALL with Overview first
    and Settings last), id() ("overview", the module ids, "settings"), path() ("/" for Overview, "/<id>"
    otherwise) and parse(); pub mod event { pub const NAVIGATE: &str = "navigate"; }; tests: every id parses back,
    the paths are unique, Overview's path is /
  - Executor: implementer
  - After: none
  - Size: small
  - Check: `cargo test -p vitals-ipc`
  - Commit: `feat(ipc): list the window sections and the navigate event`
- [x] **2 Duration, shadow and translucent colour tokens in xtask** (D2)
  - Files: `xtask/src/tokens.rs` — css_value: duration ({"value":150,"unit":"ms"} → 150ms), shadow (one
    DTCG shadow object or an array of them: offsetX offsetY blur spread color, joined by , ), a color with
    alpha below 1 → #rrggbbaa; a shadow and a duration have no role, so the rules skip them; tests for the three
    forms (150ms; 0 1px 2px 0 #0000001f, 0 4px 12px 0 #00000014 from a two-layer array; #00000052 from black
    with alpha 0.32)
  - Executor: implementer
  - After: none
  - Check: `cargo test -p xtask`
  - Commit: `feat(xtask): build duration, shadow and translucent colour tokens`
- [x] **3 Windows 11 neutral tokens, dark and light** (D1, D2)
  - Files: `crates/vitals-ui/tokens/` — base.tokens.json rewritten as the dark theme, light.tokens.json created as
    the light layer on :root[data-theme='light'], latte.tokens.json deleted, config.json naming the layers dark
    and light, coarse.tokens.json unchanged (44 px). Starting values (Windows 11 Fluent), adjusted only where
    cargo xtask check reports a pair: dark — bg #202020 (window, title bar, sidebar), surface #2b2b2b (tiles),
    border #3a3a3a, border-control #9a9a9a, text #ffffff, text-muted #c5c5c5, accent #4cc2ff, on-accent
    #000000, ok #6ccb5f, warn #fce100, danger #ff99a4; light — bg #f3f3f3, surface #ffffff, border
    #e5e5e5, border-control #8a8a8a, text #1a1a1a, text-muted #5d5d5d, accent #0067c0, on-accent #ffffff,
    ok #0f7b0f, warn #9d5d00, danger #c42b1c; the soft tints, focus, chart and category colours keep their
    names and take values of the same families (no Catppuccin value left). New: radius.tile 20 px (radius-sm 4,
    radius-md 8), shadow.tile per theme, duration.motion 150 ms, size.row 36 px, size.titlebar 32 px,
    size.caption-button 48 px, sidebar-width 232 px; type: label and caption 12 px (1.3333), body and title 14 px
    (1.4286), display and stat 24 px (1.3333); font-family-display removed;
    `crates/vitals-ui/styles/_tokens.scss` — regenerated by cargo xtask tokens;
    `crates/vitals-ui/styles/_base.scss`, `crates/vitals-ui/styles/_components.scss`,
    `crates/vitals-ui/styles/_layout.scss`, `crates/vitals-ui/styles/_chart.scss`,
    `crates/vitals-ui/styles/_mixins.scss` — var(--font-family-display) and the numeric uses of
    var(--font-family-mono) become var(--font-family) with font-variant-numeric: tabular-nums; the mixin mono
    is renamed figures (tabular figures, no family) with its two @includes; `docs/deviations.md` — the
    tokens row rewritten: Windows 11 neutral replaces Catppuccin (the brief §4), the owner's pick
    of 2026-12-07, with any value darkened or lightened for contrast named
  - Executor: implementer
  - After: 2
  - Check: `cargo test -p xtask`, `cargo xtask styles`
  - Commit: `feat(tokens): replace Catppuccin with Windows 11 dark and light`
- [x] **4 Soft tiles, compact rows, zebra tables, filled buttons, pills** (D9)
  - Files: `crates/vitals-ui/styles/_mixins.scss` — card becomes the soft tile: radius-tile, shadow-tile,
    surface, no border; `crates/vitals-ui/styles/_base.scss` — body with tabular figures; table zebra (even body
    rows on --color-bg, header without fill, no row lines, rows min-height/height --size-row); button
    neutral (surface fill, no border, hover tint) and button.primary filled with the accent and --color-on-accent,
    button.danger filled with the danger colour; colour and background transitions of --duration-motion (the
    reduced-motion block keeps cutting them); `crates/vitals-ui/styles/_components.scss` — .table-card, .notice,
    .card as tiles without borders, .tag as the filled pill (tone tint fill, tone text, --font-family), the
    static .skeleton as a gray block on --color-border with radius-md
  - Executor: implementer
  - After: 3
  - Check: `cargo xtask styles`
  - Commit: `feat(ui): restyle tiles, tables, buttons and pills`
- [x] **5 Three-state theme that follows Windows; switches move to Settings** (D3, D11)
  - Files: `crates/vitals-ui/src/preferences.rs` — Theme { System (default), Dark, Light } with code() and
    ALL, Theme::resolve(prefers_dark: bool) -> &'static str ("dark"/"light"), the window side reads
    match_media("(prefers-color-scheme: dark)"), applies the resolved code to data-theme and sets the list's
    onchange once in provide() to re-apply while the theme is System; the doc comment names the Windows
    palette and the three states; other() removed; tests (replacing the dark-default one): nothing stored and
    ru-RU → { Ru, System }; {"locale":"en","theme":"light"} → { En, Light }; {"theme":"dark"} → Dark;
    {"theme":"system"} → System; {"theme":42} and {"theme":"sepia"} → System; a serialized System reads
    back; resolve: System+dark → dark, System+light → light, Dark+light → dark, Light+dark → light;
    `crates/vitals-ui/Cargo.toml` — web-sys features MediaQueryList and HtmlDialogElement (the latter for step 8);
    `crates/vitals-ui/src/ui/appearance.rs` — create: Appearance with a heading, the language pair and the theme
    group (System, Dark, Light; aria-pressed); `crates/vitals-ui/src/ui/settings.rs` — <Appearance/> first under
    the page header; `crates/vitals-ui/src/ui/layout.rs` — the preferences section removed from the sidebar;
    `crates/vitals-ui/src/ui/mod.rs` — mod appearance; `crates/vitals-ui/src/texts.rs` — appearance texts (title,
    language label, theme label, System/Dark/Light) RU and EN, the sidebar switch texts removed
  - Executor: implementer
  - After: none
  - Check: `cargo test -p vitals-ui preferences`
  - Commit: `feat(ui): follow the Windows theme and move the switches to Settings`
- [x] **6 Window controls and the navigate listener in the bridge** (D4, D6)
  - Files: `crates/vitals-ui/src/ipc.rs` — pub enum WindowControl { Minimize, ToggleMaximize, Close },
    pub fn control_window(WindowControl), pub async fn is_maximized() -> bool, pub fn on_navigate(impl Fn(String)
    + 'static) over window.__TAURI__.window.getCurrentWindow() and window.__TAURI__.event.listen(NAVIGATE, …)
    with the event name from vitals_ipc::event; outside Tauri each is a no-op (resolves false), natively a no-op
    twin; `crates/vitals-ui/src/ui/layout.rs` — the layout registers on_navigate once and moves the router with
    use_navigate to Section::parse(id)?.path(), ignoring an unknown id
  - Executor: implementer
  - After: 1, 5
  - Check: `cargo test -p vitals-ui ipc`
  - Commit: `feat(ui): reach the window controls and core events`
- [x] **7 Line icons, the top banner, skeletons and the empty state** (D9)
  - Files: `crates/vitals-ui/src/ui/icons.rs` — create: pub enum Icon (overview, errors, disks, runners, sensors,
    startup, updates, network, optimize, settings, minimize, maximize, restore, close, alert, empty) and the Glyph
    component: an inline 24×24 SVG, fill="none", stroke="currentColor", stroke-width="1.7", round caps and
    joins, aria-hidden="true"; Lucide paths with the ISC notice in the module doc; `crates/vitals-ui/src/ui/widgets.rs`
    — Failure (same signature) renders the banner: role="alert", the alert glyph, the message, the Retry button;
    Skeleton (kind: block, rows of n, tiles of n; aria-busy); Empty (glyph and text, centered);
    `crates/vitals-ui/src/ui/mod.rs` — pub mod icons, pub mod widgets; `crates/vitals-ui/styles/_components.scss`
    — .banner (danger tint fill across the block, icon, text, the button at the end; it wraps at 720 px),
    .skeleton-rows, .skeleton-tiles, .empty
  - Executor: implementer
  - After: 4
  - Check: `cargo test -p vitals-ui`
  - Commit: `feat(ui): add line icons, the error banner and loading states`
- [x] **8 Centered confirm dialog** (D9)
  - Files: `crates/vitals-ui/src/ui/widgets.rs` — ConfirmDialog { open: Signal<bool>, title, body, confirm text,
    tone (primary or danger), on_confirm, on_cancel }: a <dialog> opened with show_modal() and closed with
    close() when open changes, Escape and Cancel call on_cancel, the focus starts on Cancel;
    `crates/vitals-ui/styles/_components.scss` — the dialog as a centered tile (max 480 px wide, radius-tile) and
    ::backdrop dimmed with a translucent token of step 3; `crates/vitals-ui/src/texts.rs` — common.cancel RU
    «Отмена», EN "Cancel"
  - Executor: implementer
  - After: 5, 7
  - Check: `cargo test -p vitals-ui`
  - Commit: `feat(ui): add the centered confirm dialog`
- [x] **9 Area chart** (D10)
  - Files: `crates/vitals-ui/src/views/chart.rs` — create: AreaChart { ticks, times, series, hits } with
    Series { kind, label, stretches: Vec<Vec<(f64, f64)>> }, line_path(&[(f64, f64)]) -> String and
    area_path(&[(f64, f64)], baseline: f64) -> String; tests: [(0,10),(10,20),(20,5)] with baseline 100 gives
    the line M0 10L10 20L20 5 and the area M0 10L10 20L20 5L20 100L0 100Z, one point gives no path, an empty
    stretch list gives none; `crates/vitals-ui/src/views/mod.rs` — pub mod chart; `crates/vitals-ui/src/ui/chart.rs`
    — create: AreaChartFigure draws the grid, the ticks, the times, per series the area (fill-opacity from a
    token) under its line and the hover titles; `crates/vitals-ui/src/ui/mod.rs` — pub mod chart;
    `crates/vitals-ui/styles/_chart.scss` — .area-<kind> and .line-<kind> for the series colours, the area fill
    translucent, the grid lines on --color-border
  - Executor: implementer
  - After: 3, 7
  - Check: `cargo test -p vitals-ui chart`
  - Commit: `feat(ui): add the area chart`
- [x] **10 Side navigation with icons and the Overview route** (D6, D11)
  - Files: `crates/vitals-ui/src/ui/layout.rs` — the sidebar (232 px) lists Section::ALL: Overview first, the eight
    modules (runners hidden as today), Settings at the foot, each an A with its glyph and its label, the active item
    on the accent tint; `crates/vitals-ui/src/ui/overview.rs` — create: OverviewPage with the page heading only
    (part 2 fills it); `crates/vitals-ui/src/ui/mod.rs` — route "" renders OverviewPage (the redirect to /errors
    removed), NotFound links home to /; `crates/vitals-ui/src/modules.rs` — Module::section() and a test that
    every Section but Overview and Settings is a Module and back; `crates/vitals-ui/src/texts.rs` — overview
    (title, nav label) RU «Обзор», EN "Overview"; `crates/vitals-ui/styles/_layout.scss` — sidebar on --color-bg
    without a border, nav rows of --size-row with glyph and label, hover and active tints, the narrow layout under
    720 px kept
  - Executor: implementer
  - Check: `cargo test -p vitals-ui modules`
  - Commit: `feat(ui): side navigation with icons and the overview route`
- [x] **11 Own title bar with the status** (D4, D5, D12)
  - Files: `crates/vitals-ui/src/ui/titlebar.rs` — create: <header class="titlebar" data-tauri-drag-region> with the
    brand mark, "Vitals" and the status pill (each non-interactive child carries the attribute too), then the
    minimize, maximize/restore (glyph by is_maximized, read again on the window resize) and close buttons with
    aria-labels calling control_window; `crates/vitals-ui/src/views/shell.rs` — create:
    title_status(Option<&HealthSummary>, Locale) -> Option<(String, Tone)>; tests: 14 days → RU «14 дней без
    падений» / EN "14 days without crashes" in Ok, 1 day → «1 день без падений» / "1 day without crashes", 0 →
    «Падение сегодня» / "Crash today" in Danger, unknown → None; `crates/vitals-ui/src/views/mod.rs` — pub mod
    shell; `crates/vitals-ui/src/ui/layout.rs` — the title bar above the sidebar and the content, the layout a
    column of the bar and a row; `crates/vitals-ui/src/ui/mod.rs` — mod titlebar; `crates/vitals-ui/src/texts.rs`
    — titlebar (minimize, maximize, restore, close labels; the status functions) RU and EN;
    `crates/vitals-ui/styles/_layout.scss` — the bar of --size-titlebar on --color-bg, caption buttons of
    --size-caption-button with a hover tint, close hover on --color-danger with --color-on-accent, the brand mark
    in accent gray tones only; `crates/vitals-ui/src/ui/icons.rs` — read only, the window glyphs exist
  - Executor: implementer
  - Check: `cargo test -p vitals-ui shell`
  - Commit: `feat(ui): own title bar with the crash streak`
- [x] **12 Test: the window grants exactly the title bar permissions** (D5)
  - Files: `src-tauri/tests/capabilities.rs` — create: reads capabilities/default.json (path from
    CARGO_MANIFEST_DIR) with serde_json and asserts windows == ["main"] and the permission set equals exactly
    core:default, core:window:allow-minimize, core:window:allow-toggle-maximize, core:window:allow-close,
    core:window:allow-start-dragging (no core:window:default beyond core:default, no allow-destroy, no
    wildcard); red until step 13
  - Executor: implementer
  - After: none
  - Risk: critical — the permissions of the window (Tauri ACL)
  - Check: `cargo test -p vitals --test capabilities`
  - Commit: `test(capabilities): pin the window permissions of the title bar`
- [x] **13 Frameless window with its permissions** (D5)
  - Files: `src-tauri/capabilities/default.json` — the four core:window:allow-* permissions of step 12 beside
    core:default, the description naming the title bar; `src-tauri/tauri.conf.json` — "decorations": false on
    the main window (resizable, min size and the rest unchanged; no debugging port); `docs/deviations.md` — row: own
    title bar without the Windows 11 Snap Layouts flyout on the maximize button (Win+Z and edge snapping stay), the
    owner, 2026-12-07
  - Executor: implementer
  - After: 11, 12
  - Risk: critical — grants new window permissions to the WebView
  - Check: `cargo test -p vitals --test capabilities`
  - Commit: `feat(window): drop the native frame for the own title bar`
- [ ] **14 Full tray menu: readings, sections, Open, Quit** (D6, D7, D8)
  - Files: `src-tauri/src/tray.rs` — `pub struct Readings { summary: HealthSummary, sensors: Option<SensorPoint>,
    latency: Option<Option<f64>>, runners: Option<(u32, u32)> } (latency: None` without a fresh sample,
    Some(None) when the probe had no answer); pub fn reading_rows(&Readings, is_russian) -> Vec<String> with the
    strings of the Acceptance (CPU temperature only or load only reads Процессор: 61 °C / `Процессор: загрузка
    23 %, and EN alike; the day plural through russian_days); create builds Sections (Разделы / Sections`, the
    labels of Section::ALL RU and EN), Open, Quit; refresh(app, &Readings, is_russian) sets the tooltip and a new
    menu with the disabled rows first; a section:<id> menu id calls crate::show_section; tests: the two
    languages with the Acceptance values, every reading missing gives no row, Some(None) latency gives the no-answer
    row, a section menu id reads back to its Section; `src-tauri/src/lib.rs` — the collector loop builds Readings
    from the summary, fresh_sensor_sample, a new fresh_latency (the last net_samples_since(now - FRESH_SECONDS)
    sample, its internet avg_ms) and fresh_runners, and calls tray::refresh; show_section(app, Section): an
    existing window is shown and focused, then emit_to(MAIN_WINDOW, event::NAVIGATE, section.id()); a closed one is
    built like show_main_window from a clone of its config with url = WebviewUrl::App(section.path());
    show_main_window stays for Open, the tray click and a second start
  - Executor: implementer
  - After: 1
  - Check: `cargo test -p vitals --lib tray`
  - Commit: `feat(tray): show the readings and open the sections`
- [ ] **15 Canon for the new design system**
  - Files: `.claude/rules/ui.md` — rewritten for the new window: the layout table with ui/icons.rs, ui/widgets.rs,
    ui/chart.rs, ui/titlebar.rs, ui/appearance.rs, views/chart.rs, views/shell.rs and ipc.rs as the only
    JS bridge (invoke, events, window controls); the design system (Windows 11 neutral dark base and light layer,
    static Windows blue, green/yellow/red status that always carries its word, soft tiles radius 20 with a shadow and
    no border, compact rows 36 px and readings 24 px, 12/14/24 Golos with tabular figures, line icons 1.7, 150 ms);
    the components and when to use each (filled primary, zebra table, area chart, pill, centered confirm dialog,
    skeleton, icon and text empty state, top banner); the theme states (System follows Windows live, a pick is
    stored); the five states stay view-model enums in views/; the gates unchanged; `CLAUDE.md` — the theme line:
    Windows 11 neutral, follows Windows by default, dark base, light on data-theme='light'; `README.md` — the theme
    sentence without Catppuccin
  - Executor: session
  - Check: `cargo test -p xtask`
  - Commit: `docs(canon): describe the Windows design system of the window`

## Risks and questions

- Part 2 coordination (stated for the other planner and the run): part 1 creates `ui/overview.rs` with the heading
  only and `ui/appearance.rs` rendered first on the Settings page; part 2 fills the overview and moves `<Appearance/>`
  into its first Settings tab, migrates the sections onto `Skeleton`, `Empty`, `ConfirmDialog` and
  `AreaChartFigure`, drops the chart types of `views/network.rs` and `views/sensors.rs` that `views/chart.rs`
  replaces, and runs after this plan, since it needs the tokens, icons, widgets and chart of steps 3–11.
- Dependencies: no new crate. web-sys gets two features, `MediaQueryList` (the theme listener) and
  `HtmlDialogElement` (the dialog) — configuration of an existing dependency, named here for the owner's yes;
  `Cargo.lock` does not change.
- `xtask` gains the `duration`, `shadow` and alpha forms (D2). It is the design gate's code, but no rule, bar or id
  changes; flagged in case the owner reads any `xtask` edit as a gate change.
- The tray sections are a submenu (D8), not ten flat rows; the spec says "links to the sections" without a shape.
- The title bar status is the crash streak (D12); the spec says only "status next to the name".
- With `decorations: false` the resize borders and the Windows 11 rounded corners and shadow come from Tauri's
  undecorated window on Windows; the live check confirms resizing from every edge. If an edge does not resize, that is
  a finding for the run, not a silent workaround.
- With a stored `System` and Windows in light mode, `index.html` still starts with `data-theme="dark"` for the moment
  before the WebAssembly applies the theme (the CSP forbids an inline script); a dark flash at start is possible and
  is noted in the PR if seen.
- The Unbounded font files and their `@font-face` rules in `crates/vitals-ui/assets/fonts.css` are unused after
  step 3; deleting them needs the owner's yes and is left out.
