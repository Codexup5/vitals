---
paths:
  - 'crates/vitals-ui/**'
  - 'crates/vitals-ipc/**'
  - 'xtask/**'
---

# The window canon (crates/vitals-ui, crates/vitals-ipc)

The window is Leptos compiled to WebAssembly, inside the Tauri window of the core. Since 2026-10-27 the whole panel is
Rust (the user's decision); this file replaces the kit's web-react `architecture.md`, `code.md` and `styles.md` and keeps
their ideas where they still hold. Every rule names its machine check; a rule without one is checked by review.

## 0. The criterion

Architecture is the cost of the next change. A new screen touches its view model, its component, its texts and its
styles, and it is clear which files those are.

## 1. Layout

| Where                              | What lives there                                                                                   |
| ---------------------------------- | -------------------------------------------------------------------------------------------------- |
| `crates/vitals-ipc`                | the contract, a module per domain: command names, argument and answer types, the `Section` list and the core events |
| `crates/vitals-ui/src/views`       | a screen as data: pure functions from the answers of the core to a view model, with `cargo test`   |
| `crates/vitals-ui/src/views/chart.rs` | the area chart as data: scales, the line and its filled area, ticks                             |
| `crates/vitals-ui/src/views/shell.rs` | what the frame shows: the crash streak, the value and badge of each section, the PC card      |
| `crates/vitals-ui/src/views/dots.rs` | the dot chart as data: the lit and the empty squares of a two-hour series, its label          |
| `crates/vitals-ui/src/views/readings.rs` | the four reading tiles of Overview                                                        |
| `crates/vitals-ui/src/views/usage.rs` | what takes the system drive: the bar and its legend                                          |
| `crates/vitals-ui/src/views/advice.rs` | the verdict of Overview and the list of what to do                                          |
| `crates/vitals-ui/src/views/disks/` | the Disks page as data, beside its parent `disks.rs`: the ticks, the verdict, the lists, the folder groups, the volumes and drives, the cleanup |
| `crates/vitals-ui/src/overview_store.rs` | the one overview answer, shared by the frame and the page                                 |
| `crates/vitals-ui/src/ui`          | Leptos components: they draw a view model and wire events, nothing more                            |
| `crates/vitals-ui/src/ui/disks/`   | the blocks of the Disks page, components only; its parent `disks.rs` calls the core                |
| `crates/vitals-ui/src/ui/widgets.rs` | the shared pieces: the top banner, pill, skeleton, empty state, centered confirm dialog          |
| `crates/vitals-ui/src/ui/chart.rs` | the area chart component                                                                           |
| `crates/vitals-ui/src/ui/icons.rs` | every icon: inline line SVG, stroke 1.7; no icon font, no image files                              |
| `crates/vitals-ui/src/ui/titlebar.rs` | the own title bar: drag region, the name with its status, minimize, maximize, close           |
| `crates/vitals-ui/src/ui/appearance.rs` | language and theme switches, shown in Settings                                              |
| `crates/vitals-ui/src/texts.rs`    | every interface text, `RU` and `EN` values of one struct                                           |
| `crates/vitals-ui/src/format.rs`   | numbers, sizes and dates per language                                                              |
| `crates/vitals-ui/src/ipc.rs`      | the only JS bridge: `invoke` with a deadline and one `IpcError`, core events, the window controls  |
| `crates/vitals-ui/styles`          | SCSS on tokens; `_tokens.scss` is built from `tokens/` by `cargo xtask tokens` and never edited    |
| `xtask`                            | styles, tokens, the design and style checks, the command permission check, the size budgets, commit headers, the OUI data |

## 2. Code

- **A wire type lives once**, in `vitals-ipc`. A field renamed in the core is a compile error in the window (cargo).
- **A component draws, a view model decides.** Counting, choosing, formatting and the five states (loading, empty,
  error, partial, ready) are an enum from `views/`, tested natively (`cargo test`); a component matches on it.
- **No interface string in code** outside `texts.rs` and the tray of the core: the Cyrillic check of `kit.json`. A text
  with a value in it is a function in the catalog; a missing text in one language does not compile.
- **State:** what must survive a reload lives in the address (the errors screen: range, kinds, page); answers of the
  core live in a `LocalResource`; local UI (the pressed group of the folder map) in a signal. Preferences go through
  `PreferencesStore`.
- **Errors:** every failure of a call is an `IpcError` with a kind; the screen shows what happened and a retry
  (`Failure`), never a raw message. A failed block keeps the rest of the screen alive.
- **Clippy pedantic** with the deny list of the workspace, natively and for `wasm32-unknown-unknown`; an `#[allow]`
  names its reason (review).

## 3. The design system

The owner's picks of 2026-12-07 (`docs/design/window-spec.json`), overridden on 2026-12-28 by the design `pixel` of the
round `overview` (`docs/design/rounds.json`): its foundation holds in the whole window, its layout on Overview and the
frame. On 2026-12-29 the design `fused` of the round `disks` took over the Disks page. A change of a pick is the owner's
decision.

- **Colour.** Deep neutral grounds; `tokens/base.tokens.json` is the dark theme, `light.tokens.json` the layer on
  `:root[data-theme='light']`. The accent is the static Windows blue (not the live system accent). Status is green
  for ok, coral for a warning and crimson for a danger, never yellow or amber; it always carries its word too, never
  colour alone. The verdict of Overview and the one of Disks are filled with the alarm coral or the calm green. Each reading has its own hue.
- **Theme.** `System | Dark | Light` in `preferences.rs`: `System` is the default and follows Windows live through
  `prefers-color-scheme`; a pick in Settings is stored. Language and theme live in Settings, not in the frame.
- **Shape and density.** Soft tiles: radius 20, a shadow, no border; a control 22 (12 on Disks), a block inside a tile 14. Compact:
  rows 36 px, readings 24 px; the rows of the navigation are 40 px.
- **Type and motion.** Onest with tabular figures for every number; the scale 12 / 14 / 24, and on Overview, Disks and the
  frame also 13, 16 and the 30 px verdict; Handjet only for the big digits of the reading tiles and the two readings of
  the Disks verdict; line icons of
  `ui/icons.rs`; transitions 150 ms with no bounce, none under `prefers-reduced-motion`.
- **Frame.** Side navigation 232 px with icon, label and the value of the section, Overview first, the
  current row inverted, a coral badge on a section that needs attention, the PC card (uptime, last check, "Check again")
  above Settings; the own title bar (`decorations: false`);
  close destroys the window and the panel stays in the tray.

## 4. Components

| Need                         | Component                       | Rule                                                           |
| ---------------------------- | ------------------------------- | -------------------------------------------------------------- |
| the main action of a screen  | `button.primary` (filled)       | one per screen or dialog; `button.danger` for a destructive one |
| rows of records              | `table` (zebra, 36 px rows)     | every table is zebra; figures right-aligned and tabular        |
| a value over time            | `AreaChartFigure` + `views/chart.rs` | a line with its fill; the view model computes the paths   |
| a reading of the last two hours | `DotsFigure` + `views/dots.rs` | 24 columns of 8 squares, one per five-minute sample; a gap stays empty |
| a status                     | the pill (`Tag`)                | carries its word and its tone; a danger is filled, the rest are soft |
| a confirmation               | `ConfirmDialog`                 | centered modal over a dimmed window; every change to the system |
| loading                      | `Skeleton`                      | grey blocks of the shape to come; static                       |
| nothing to show              | `Empty`                         | an icon and a text, centered                                   |
| a failed call                | `Failure` (top banner)          | the data below stays; the banner offers a retry                |

## 5. Styles and accessibility

- Spacing, font sizes, radii, colours, shadows and durations are `var(--…)` tokens; 1–3 px is an optical correction;
  a line height has no unit; `!important` lives only in the reduced-motion block (`cargo xtask check`).
- Anything interactive is a native element: `button` for an action, `a href` for navigation. One global
  `:focus-visible` rule. A chart kind carries its texture as well as its colour.
- Targets: `--touch-target` 32 px with a fine pointer, 44 px with a coarse one. Text zooms to 200 % (Ctrl+ in the
  window, `zoomHotkeysEnabled`).
- Skeletons are static; animation respects `prefers-reduced-motion`.

## 6. Design rules

`cargo xtask check` judges the token data in every theme and pointer context, as the kit's `tokens:check` did.

| Id                     | Rule                                                                                                   |
| ---------------------- | ------------------------------------------------------------------------------------------------------ |
| `design/grid`          | a token of role space, size or target is a multiple of 4 px; 1–2 px only for lines                     |
| `design/lh-unitless`   | a line-height token is a number                                                                        |
| `design/lh-grid`       | font size × line height is a multiple of 4 px within 0.01 px; a one-line role is exempt                |
| `design/contrast-text` | every text token reaches 4.5:1 on every surface it meets in every theme, a `large` one 3:1             |
| `design/contrast-ui`   | every ui token reaches 3:1 on every surface it meets                                                   |
| `design/target-fine`   | a target token is at least 24 px                                                                       |
| `design/target-coarse` | a target token is at least 44 px under `any-pointer: coarse`                                           |

## 7. Gates

| Gate                                                     | Command                                                              |
| -------------------------------------------------------- | -------------------------------------------------------------------- |
| formatting                                               | `cargo fmt --all -- --check`                                         |
| design tokens, a stale `_tokens.scss`, the style rules, one permission per command | `cargo xtask check`                                                  |
| clippy, native and WebAssembly                           | `cargo clippy --workspace --all-targets`, `-p vitals-ui --target wasm32-unknown-unknown` |
| tests                                                    | `cargo test --workspace`                                             |
| commit headers and the PR title                          | `cargo xtask commits`, `cargo xtask header` (CI)                     |
