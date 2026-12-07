# Vitals — the study behind the kit settings page

Studied 2026-12-07. Every claim names its source; the per-setting records are in `analysis.json`, the design screens in
`configurator/pack.mjs`.

## The project

- A local Windows PC health panel, all Rust: Tauri 2 core, Leptos/WebAssembly window, no back end, no telemetry
  (`CLAUDE.md`, `docs/blueprint.md`).
- One user, one PC (OLEGPC): the owner. Texts in Russian and English (`crates/vitals-ui/src/texts.rs`).
- Screens (no overview page yet): errors and crashes, disks and cleanup, runners and Docker, sensors, startup and services, updates, network,
  optimization, settings (`crates/vitals-ui/src/views/`).
- The window is a desktop window only: 1280×800 by default, 720×520 at the least (`src-tauri/tauri.conf.json`). There is
  no phone layout; the phone and desktop devices of the kit page apply to the kit board, not to the panel.

## Design system as it is

- Tokens in DTCG JSON, compiled to `styles/_tokens.scss` by `cargo xtask check`
  (`crates/vitals-ui/tokens/base.tokens.json`, `coarse.tokens.json`).
- Catppuccin Mocha by default, Latte on `data-theme='light'` (`crates/vitals-ui/src/preferences.rs`,
  https://catppuccin.com/palette). Accent Lavender `#b4befe`, on-accent Crust `#11111b`.
- Spacing on a 4 px grid (4…32), radii 8 and 12, type roles 12/14/16/24/32, sidebar 240 px, content 960 px, touch
  target 32 px for a mouse and 44 px on a coarse pointer (`base.tokens.json`, `coarse.tokens.json`).
- Fonts: Golos Text, Unbounded for display, Maple Mono for numbers (`base.tokens.json`).
- No UI kit: Leptos components of the project (`crates/vitals-ui/src/ui/`); the React kits of the kit canon do not
  apply (the move from React on 2026-10-27, `CLAUDE.md`).

## References (same kind of product)

- HWiNFO — https://www.hwinfo.com/ — a dense sensor table with min/max/average per reading: the model for the sensors
  screen's numbers.
- LibreHardwareMonitor — https://github.com/LibreHardwareMonitor/LibreHardwareMonitor — the source the panel reads
  (`sensors::lhm`); a tree of readings, no styling: shows what the panel adds.
- Process Explorer — https://learn.microsoft.com/en-us/sysinternals/downloads/process-explorer — colour used only for
  state, everything else neutral: the rule the panel's ok/warn/danger tokens follow.
- Windows 11 Settings — https://learn.microsoft.com/en-us/windows/apps/design/ — a left navigation of 240–320 px and
  rounded cards: the frame the panel sits next to on the desktop.
- Windows NavigationView — https://learn.microsoft.com/en-us/windows/apps/design/controls/navigationview — left pane
  with labels, a compact icon rail and top tabs as the three standard modes: the three navigation options of UI-0.
- Nord — https://www.nordtheme.com/docs/colors-and-palettes — a cold four-group palette with dark and light sets; its
  red `#bf616a` gives 2.5:1 on the dark raised surface, so the option lightens it to `#e08a93` (3.9:1).

## The kit canon

- `kit-configurator rules`: touch targets from 44×44 is a fail-level rule; spacing and radii on the 4 px scale, text
  contrast WCAG AA. The panel holds 44 px on a coarse pointer and 32 px for a mouse (a deliberate deviation, see
  `docs/deviations.md`).
- `.claude/rules/ui.md` is the window canon of the project; there is no `.claude/rules/styles.md`.

## Capacity

- Computer: 24 threads, 64 GB memory, 309 GB free on C (`kit-configurator collect`); Docker 29.9.3 with 16 CPUs and
  25 GB for its VM (`docker info`).
- Subscription: 1470 units over 7 days, the main session 52 % (`kit-doctor usage --days 7`). The plan is not in any
  file: a guess, Max 20x, because that spend is above what Max 5x carries.
- Money: CI runs on the self-hosted runner `OlegPC-vitals` (variable `CI_RUNNER=vitals`), no paid minutes
  (`gh api …/actions/runners`, `gh variable list`, global `CLAUDE.md`). No hosting: the panel is a local exe.
- Time: 4 commits and 10 merged PRs in the last 30 days, plans run through `/kit:ship` (`git log`, `gh pr list`,
  `docs/plans/`). Work from the PC, sometimes through Remote Control from the phone (skill `rcs`).

## UI-0: the window redesign (issue #33)

The owner dislikes the whole current window (2026-12-07). The pack offers four screens whose picks combine in one
preview, drawn on the panel's own database on OLEGPC (2026-12-07: snapshots, days, sensor_samples, net_samples,
devices, events), in Russian, in a dark and a light frame of 1280×800 and the minimum 720×520:

- **Structure and navigation** — left menu (now), icon rail, top tabs, an overview of tiles with Ctrl+K; first screen:
  the first module (now) or a new overview.
- **Visual style** — blueprint (now), Windows 11, instrument panel, soft tiles; numbers in a mono font (now) or the text
  font with tabular figures.
- **Density** — comfortable (now, 44 px rows), compact (36 px), dense (28 px, under the 32 px target of the window
  canon, so its check is red).
- **Palette** — Catppuccin (now), Windows neutral, Nord, graphite and amber; each a dark and a light set with the WCAG
  ratios computed in the check panel; the first-start theme: dark (now) or the Windows theme.

The pick feeds the UI-1 plan; nothing changes in the code before it.

## Sections left out

- No technology screen: the stack is fixed (Rust, Tauri, Leptos) and has no UI kit to pick.
- No content screen: the texts are a compiled struct with RU and EN; a choice there is a code change, not a setting.
