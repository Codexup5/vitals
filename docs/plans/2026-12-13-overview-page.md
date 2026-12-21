# Plan: rebuild the Overview page end to end on one core command that judges the PC

Phase 1 ran on `feat/overview-page` (PR #60, merged), phase 2 runs on `feat/overview-verdict`. Done means every Acceptance criterion holds. Each step is its own commit, and its step gates
are green after it, except a test step, whose tests may stay red until the next step; `kit-verify` runs once at the end
of the run. A step is a coherent chunk of work — one behaviour with every file it needs, not one file — and a plan has
at most 20 steps. The file is deleted after the merge.

Roadmap stage R, first page (`docs/plans/2026-12-07-roadmap.md`, stage note R). Two phases in one file: phase 1 is the
core command, its contract, its permission, the tone and attention logic in the core, and the window switched to that
one command with today's tile markup. Phase 2 is the new view, in a PR of its own. On 2026-12-22 the owner dropped the
two design rounds it waited for: it takes the style already picked in `docs/design/window-spec.json`, and the owner
corrects it in the running panel. Its steps were revised against the merged code on 2026-12-22. Phase 1 is a working page
alone, and its Acceptance is checked without phase 2.

## Acceptance

- (phase 1) Every gate of `CLAUDE.md` is green: `cargo fmt --all -- --check`, `cargo xtask check`, clippy native and
  `wasm32-unknown-unknown` with `-D warnings`, `cargo test --workspace --locked`. Oracle: spec — `CLAUDE.md`, the gates
  block
- (phase 1) The Overview page makes one call into the core, `overview`, and none of the nine it made before
  (`health_overview`, `disks_overview`, `runners_overview`, `sensors_history`, `startup_overview`, `updates_status`,
  `network_overview`, `optimize_overview`, `runners_present`). Over 120 s on the open page it makes no further call.
  Measured in the dev panel: an invoke counter goes in over CDP, the page is entered from Settings, and the calls are
  read 120 s later. Oracle: spec — the owner's decisions 2 and 3 (D1, D6 of this plan)
- (phase 1) Each part's tone follows the table of D2, and the core tests pin every row of it. The expected values are
  the cases of the tests of `crates/vitals-ui/src/views/overview.rs` at `1fa8bb9`, ported unchanged. Oracle: spec —
  D2 of this plan; `crates/vitals-ui/src/views/overview.rs` tests at `1fa8bb9`
- (phase 1) The attention list of the answer holds the parts whose tone is Warn or Danger, and only those. Danger comes
  first, then Warn, each in the module order (errors, disks, runners, sensors, startup, updates, network, optimize). A
  Todo (Optimization, and Updates since Q1) never counts as attention. For the tones `[errors Warn, disks Danger, startup Warn, optimize
  Todo, network Ok, sensors none]` the list is `[disks, errors, startup]`. Oracle: spec — the owner's decisions 5 and 6
  (D3 of this plan)
- (phase 1) A failing source fails only its own part (`{"Err":{"kind":…,"message":…}}`) and the other parts still
  answer. On a PC with no runner folder and no `docker.exe` on PATH, `runners` is `null` and the page shows no runners
  tile. Oracle: spec — the owner's decision 2 (D1 of this plan)
- (phase 1) `capabilities/default.json` grants exactly its previous ids plus `allow-overview`, `command::ALL` lists
  `overview` exactly once, `generate_handler!` registers `commands::overview::overview`, and `cargo xtask check` agrees.
  Oracle: spec — `.claude/rules/rust.md` §1 "one permission per command"; the expected list is the one of
  `src-tauri/tests/capabilities.rs` at `1fa8bb9` plus `allow-overview` (step 1.5)
- (phase 1) The fixture of step 1.5 serializes to exactly the JSON written in step 1.5 and reads back equal to itself.
  Oracle: spec — step 1.5 of this plan
- (phase 1) The sensors tile reads only the latest stored sample. A sample older than 15 min (900 s; a sample exactly
  900 s old still counts) reads as empty, and the page never calls `sensors_live`. Oracle: spec — `docs/perf-baseline.md`
  "Cause and fix, 2026-12-13"
- (phase 1) The page is walked in `cargo tauri dev` (CDP into WebView2, `docs/known-issues.md`). Route `/`, entered from
  the side navigation. The walk sees: loading (a skeleton of the tiles while `overview` is held back); ready (today's
  tile grid, a tone pill with its word on each judged tile, Optimization's pill reading "To do"/"К применению");
  partial (one part answered as `Err`: its tile says so, a banner names "1 section did not answer" with Retry, and the
  other tiles stand); all failed (every part `Err`: the Failure banner with Retry, no tiles). Each state is seen in ru
  and en and in dark and light. Oracle: design — `docs/design/window-spec.json` `groups.sections.ov` "Tiles" and
  `groups.components` (`loading` skel, `error` banner, `badges` pill), route `/`
- (phase 1) Idle is measured on the release build with `powershell -NoProfile -File scripts/measure.ps1` (default settle
  320 s) and recorded in `docs/perf-baseline.md` next to the baseline of 63 ms CPU / 60 s and 100.6 MB. It stays within
  the budgets: private working set at most 120 MB, idle CPU at most 0.1 % over 60 s. Oracle: spec — `docs/perf-baseline.md`
  "Budgets" and "Cause and fix, 2026-12-13"
- (phase 2) On top: the verdict. With an attention list it reads "N sections need attention" (ru plural), whatever else
  failed. Without one it reads "All OK", or "No problems in the sections that answered" when a part failed or the
  drives have no tone (D9). Oracle: spec — the owner's decision of 2026-12-22 and D9 of this plan
- (phase 2) Below the verdict stand the attention sections in the order of `Overview.attention` (Danger first), each a
  link to its section, then every other present section in module order; no section stands in both. Oracle: spec — D3
  and D10 of this plan
- (phase 2) One press of Refresh makes exactly one `overview` call, a press while it runs makes none, and with no press
  there is no call in 120 s. The last answer stays on screen while it runs. Oracle: spec — the owner's decision of
  2026-12-22, counted over CDP as in 1.9
- (phase 2) The page is walked at route `/` in ru/en and dark/light, in the loading, ready, partial and all-failed
  states, and with the drives unjudged. Oracle: design — `docs/design/window-spec.json` `groups.sections.ov` "Tiles"
  and `groups.components`, route `/`
- (phase 2) Idle re-measured after phase 2 as in phase 1, within the same budgets. Oracle: spec — `docs/perf-baseline.md`
  "Budgets"

## Decisions and trade-offs

- **D1 One command, a part per module, each its own Result.** `vitals_ipc::overview` (new module, re-exported from the
  crate root) holds the following.
  - `command::OVERVIEW = "overview"`.
  - `Tone { Ok, Todo, Warn, Danger }`, camelCase on the wire, with `const fn is_attention(self) -> bool` (Warn,
    Danger).
  - `PartId { Errors, Disks, Runners, Sensors, Startup, Updates, Network, Optimize }`, camelCase; `Section` has no
    serde and is not widened for this.
  - `pub type Part<T> = Result<T, CommandErrorBody>`; serde writes it `{"Ok":…}` / `{"Err":…}`.
  - `Overview` with its fields in this order: `errors: Part<ErrorsPart>`, `disks: Part<DisksPart>`,
    `runners: Option<Part<RunnersPart>>` (`None`: no runners on this PC, as `runners_present` decides today),
    `sensors: Part<SensorsPart>`, `startup: Part<StartupPart>`, `updates: Part<UpdatesPart>`,
    `network: Part<NetworkPart>`, `optimize: Part<OptimizePart>`, `attention: Vec<PartId>`.

  The parts, each with `tone: Option<Tone>` last (`None` = nothing to judge):
  - `ErrorsPart { days_without_crash: Option<i64>, has_history: bool, crash_like: u32 }`.
  - `DisksPart { volume: Option<SystemVolume { letter: String, free_bytes: u64, used_pct: u8 }> }`.
  - `RunnersPart { counted: Option<RunnerCount { online: u32, total: u32 }>, is_docker_running: bool }`.
  - `SensorsPart { sample: Option<SensorPoint> }`.
  - `StartupPart { listed: u32, starting: u32, heavy: u32 }`.
  - `UpdatesPart { pending: u32, is_busy: bool, checked_at: Option<i64>, no_winget: bool }`.
  - `NetworkPart { internet: Option<Probe> }`.
  - `OptimizePart { todo: u32, held: u32, offered: u32 }`.

  Every struct is camelCase and derives `Debug, Clone, PartialEq, Serialize, Deserialize` (`Eq` where no `f64` is
  inside).

  Why this shape: the owner's decision 2. One failing source leaves the rest shown, and the window computes no tone.
  Alternatives weighed: an enum `Ready|Failed` per part repeats what `Result` already is; a flat answer with an error
  list loses which part failed. The canon (`CLAUDE.md` "One contract") and KISS decide it.
- **D2 The tone table, in `vitals_core::overview`.** These rules move unchanged from the tiles of
  `crates/vitals-ui/src/views/overview.rs`:
  - errors: no history → `None`; `days_without_crash == Some(0)` → Danger; crash-like > 0 → Warn; else Ok. Crash-like
    is crashes + bsod + whea + gpu_reset + app_crashes over the last `CRASH_DAYS = 30` days, today included.
  - disks: any Unhealthy → Danger; any Warning → Warn; non-empty and all Healthy → Ok; else `None`. The volume is the
    system drive (`SystemDrive` without its colon, `C` when unset), or the first fixed volume; without any volume the
    tone is `None`. `used_pct` is rounded half up and capped at 100; a total of 0 gives 0. Owner's answer to Q2: the
    system volume's free space below `vitals_core::alerts::DISK_MIN_GB` GiB (the alerts' unit, `free / 2^30 < 50`)
    raises the tone to at least Warn, also when no drive is listed; Danger from health stays Danger.
  - runners: not counted → `None`; total 0 → `None`; online == total → Ok; online 0 → Danger; else Warn.
  - sensors: no sample, or one older than `FRESH_SECONDS = 900` → no sample and `None`. With a sample, the CPU
    temperature decides: ≥ `CPU_HOT_C` (95) → Danger, ≥ `CPU_WARM_C` (85) → Warn, else Ok. A sample without a
    temperature gives `None`.
  - startup: none listed → `None`; any enabled High-impact program → Warn; else Ok.
  - updates: `no_winget` → `None`; pending > 0 → Todo (owner's answer to Q1: like Optimization, never attention);
    checked once → Ok; never checked → `None`.
  - network: no sample of the last 24 h → `None`; no reply → Danger; loss > 0 → Warn; else Ok.
  - optimize: todo > 0 → Todo; else Ok. `todo` counts the Base rows with no `unmet` that are `is_default` and Todo
    (today's `default_checks(_, &[])`), `held` counts the Base rows with no `unmet` that are Done, and `offered`
    counts the Base rows with no `unmet`.

  Two rules change on the owner's answers to Q1 and Q2 (updates Todo, low free space Warn); no other threshold moves.
- **D3 Attention is decided in the core.** `vitals_core::overview::attention_of(&[(PartId, Option<Tone>)]) ->
  Vec<PartId>` keeps Warn and Danger, puts Danger first and keeps the given order within each tone. The command passes
  the answered parts in module order, and the window draws the list it gets. Phase 1 already carries it, so phase 2
  only draws it. The owner placed the tone and attention logic in the core, so the UI does not count.
- **D4 Sources: caches, cheap reads, in parallel.** The command (`#[tauri::command(async)]`) gathers each part on its
  own thread of `std::thread::scope`; a thread that dies becomes `Err` with kind `io` for that part only (a panic
  only in a debug build: the release aborts, `panic = "abort"`). The drives have 10 s, then their part is `Err`. Each thread
  opens its own `Storage`, as every command does. The sources:
  - errors: `collector::summary_from` plus `days_between` and `first_day`.
  - disks: `vitals_win::disks::volumes()` and `physical_disks()`, WMI, as the tile does today. This is the one source
    left without a cache.
  - runners: `vitals_win::runners::is_present()`. The counts come from the alerts check's cache
    (`vitals_core::alerts::RUNNERS_KEY`, fresh for `FRESH_SECONDS`, read by `runners_seen`), and Docker from the
    process list (`is_docker_running`). `gh` and `docker` are never started.
  - sensors: `latest_sensor_sample`. `sensors_live` is never called (`docs/perf-baseline.md`).
  - startup: a reading without signatures, `vitals_win::startup::weights()`. `WinVerifyTrust` per program is the slow
    part of `startup_overview`, and the overview needs only "on" and the impact.
  - updates: `state.updates.status()`, the job's in-memory cache. No winget is run.
  - network: the last of `net_samples_since(now - 24 h)`.
  - optimize: `vitals_win::optimize::facts()` and `plan::rows_of`, as `optimize_overview` does.

  The 15-minute freshness lives once, in `vitals_core::overview` (`FRESH_SECONDS`, `is_fresh`, `runners_seen`), and
  `src-tauri/src/lib.rs` (`fresh_runners`, `fresh_sensor_sample`, the tray and `--status`) reads it from there.
- **D5 Shared bars live in the contract.** The CPU and GPU temperature bars (85/95 and 80/90) move from
  `crates/vitals-ui/src/views/sensors.rs` to `vitals_ipc::sensors` (`CPU_WARM_C`, `CPU_HOT_C`, `GPU_WARM_C`,
  `GPU_HOT_C`), next to `MAX_SENSOR_HOURS`, the precedent for a shared bar. The core's overview and the Sensors page
  then read one number. The rule shapes without a number (the probe rule, the worst drive, the crash-like kinds) stay
  written in their section views until those pages are rebuilt in R (Q4). The window cannot call the core's functions,
  and widening R past this page is out of scope.
- **D6 Phase 1 keeps today's markup and drops the timer.** `ui/overview.rs` draws the same tile grid from one
  `LocalResource` of `overview`: the same classes, `Tag`, `Empty`, `Skeleton`, `Failure` and the partial banner. The
  60 s and 5 s sensor re-reads go, since the owner's decision 3 allows no polling. Until phase 2 brings Refresh, the
  page reads again on open and on Retry. Optimization's pill gets its own word (`tone_todo`), so a Todo no longer
  reads "Attention" (decision 6).
- **D7 Tests under `tests: on`.** Kit mode `canon`, no `testsRequired`. The tone logic moves from the window to the
  core, and the tile view model is rewritten. Both get characterization test steps first, with the expected values of
  today's tests (1.2, 1.7). The step that grants a permission is `Risk: critical`, and its test step pins the
  capability, the contract names and the wire shape (1.5). `weights()` and `is_docker_running()` are Windows reads
  without a pure part beyond `weight_of`, which the existing startup tests cover through `entry_of`. Their new test is
  a Test lane card.
- **D8 Live states through an invoke override.** The window calls `window.__TAURI__.core.invoke` at each call
  (`crates/vitals-ui/src/ipc.rs`, `bridge`). Over CDP the session wraps it for `overview`: it holds the promise for
  loading, answers with one part `Err` for partial and every part `Err` for all failed, then presses Retry. Nothing
  is committed for it.

- **D9 Drives without a tone hold back "All OK".** `physical_disks()` answers an empty list when WMI fails, so the disks
  part is `Ok` with no tone, and nothing on the tile says why. The view model treats that as not answered: the verdict
  is `Partial`, and the disks tile adds "drive health unknown" to its hint, which is true for an empty list and for a
  drive Windows calls unknown. The other parts without a tone name their reason on their own tile (Docker is off,
  never checked, no data) and do not hold it back. Alternatives: every part without a tone holds it back, then a PC
  whose updates were not checked since the start, or whose CPU gives no temperature, never reads "All OK"; or
  `physical_disks()` returns a `Result`, which is the cleaner contract but changes the core, the Disks page and the MCP
  tool, and loses the free space from the tile. Recorded as a follow-up under "After the merge".
- **D10 Attention sections are the same tiles.** The owner picked "Tiles, 8 cards with readings" for this page, so the
  attention list is a tile grid of its own under a heading, and the calm tiles are a second grid. A list of rows would
  need new markup and lose the reading. A call that fails as a whole still replaces the page with the banner, as every
  other page does: an old "All OK" under a failure would mislead.

**Out of scope:** the other pages' rebuilds and their tones, NVML (P5), live metrics on the Overview, design canvas
work, new thresholds beyond Q2's reuse of `DISK_MIN_GB`, the alerts check's runner rule
(Q3, kept as is).

## Phase 1 — the overview command and the window on it

- [x] **1.1 Add the overview contract and share the temperature bars** (D1, D5)
  - Files: `crates/vitals-ipc/src/overview.rs` — create: `command::OVERVIEW`, `Tone` with `is_attention`, `PartId`,
    `Part<T>`, `Overview`, the eight parts, `SystemVolume`, `RunnerCount`, exactly as D1, with doc comments; no
    tests yet (1.5); `crates/vitals-ipc/src/lib.rs` — `pub mod overview;`, `pub use overview::*;`,
    `pub use crate::overview::command::*;` in `command`, but **not** `OVERVIEW` in `ALL` (1.6 does that with the
    handler and the permission); `crates/vitals-ipc/src/sensors.rs` — `pub const CPU_WARM_C: f64 = 85.0`,
    `CPU_HOT_C = 95.0`, `GPU_WARM_C = 80.0`, `GPU_HOT_C = 90.0` with the reasons now on the consts of
    `views/sensors.rs`; `crates/vitals-ui/src/views/sensors.rs` — drop its four consts and read the ones of
    `vitals_ipc`; its tests stay as they are
  - Executor: implementer
  - Check: `cargo test -p vitals-ipc --locked`, `cargo test -p vitals-ui --locked views::sensors`
  - Commit: `feat(ipc): add the overview contract and share the temperature bars`
- [x] **1.2 Pin the overview tones in the core** (D2, D3, D7)
  - Files: `crates/vitals-core/src/overview.rs` — create with the final signatures, each body
    `unimplemented!("overview: {args:?}")` naming its parameters: `pub const FRESH_SECONDS: i64 = 900`,
    `pub const CRASH_DAYS: u32 = 30`, `is_fresh(time, now) -> bool`,
    `errors_part(days_without_crash: Option<i64>, has_history: bool, days: &[DayRow]) -> ErrorsPart`,
    `disks_part(volumes: &[Volume], drives: &[DiskHealth], system_drive: &str) -> DisksPart`,
    `runners_seen(text: &str, now: i64) -> Option<RunnerCount>`,
    `runners_part(counted: Option<RunnerCount>, is_docker_running: bool) -> RunnersPart`,
    `sensors_part(latest: Option<SensorPoint>, now: i64) -> SensorsPart`, `cpu_temp_tone(temp_c: f64) -> Tone`,
    `StartupWeight { is_enabled: bool, level: Option<ImpactLevel> }`,
    `startup_part(weights: &[StartupWeight]) -> StartupPart`, `updates_part(status: &UpdatesStatus) -> UpdatesPart`,
    `network_part(latest: Option<&Probe>) -> NetworkPart`, `probe_tone(probe: &Probe) -> Tone`,
    `optimize_part(rows: &[TweakRow]) -> OptimizePart`,
    `attention_of(tones: &[(PartId, Option<Tone>)]) -> Vec<PartId>`, and a `#[cfg(test)] mod tests` with these
    cases.
    errors: (12, one day of 40 `errors`) → crash_like 0, Ok; (3, days crashes 2 + app 1 and app 4) → 7, Warn;
    (0, crash 1) → Danger; bsod, whea and gpu_reset count, nv_container, iommu and errors do not; no history → `None`.
    disks: D 100/90 GiB and C 200/50 GiB, one Healthy drive, "C" → C, 50 GiB free, 75 %, Ok; only D and no drive → D,
    10 %, `None`; no volume → `None`; drives [H,U,W] Danger, [H,W] Warn, [H,H] Ok, [H,Unknown] `None`, [] `None`;
    used 3/2 → 33, 3/1 → 67, 0/0 → 0, total 10 free 20 → 0; C with 49 GiB free and [H] → Warn, C with 50 GiB free
    and [H] → Ok, C with 49 GiB free and no drive → Warn, C with 49 GiB free and [U] → Danger (new rows, Q2).
    runners: 2/2 Ok, 1/2 Warn, 0/2 Danger, 0/0 `None`, not counted `None`; `runners_seen`
    `{"online":2,"total":3,"at":1000}` at 1900 → 2/3, at 1901 → `None`, `not json` → `None`.
    sensors: 71.4 °C at its own time → sample kept, Ok; 84.9 Ok; 85.0 Warn; 95.0 Danger; load only → `None`; sample
    at 1000 read at 1900 kept, at 1901 dropped with `None`; no sample → `None`.
    startup: [on High, on Low, off High] → 3 listed, 2 starting, 1 heavy, Warn; [on, no impact] → Ok; [] → `None`.
    updates: 3 pending checked → Todo (was Warn, Q1); 0 checked → Ok; 0 never → `None`; `no_winget` → `None`; phase Checking →
    `is_busy`.
    network: 12 ms 0 % → Ok; 40 ms 10 % → Warn; no reply 100 % → Danger; no sample → `None`.
    optimize: FileExtensions Base Done, ClassicContextMenu Base Todo, EndTask Base Todo, GameMode Games Todo, all
    default → 2/1/3, Todo; only FileExtensions Done → 0/1/1, Ok; a Base Todo row with `unmet` counts nowhere; a Base
    Todo row that is not default counts in `offered` only.
    attention: the list of the Acceptance item → `[Disks, Errors, Startup]`.
    `crates/vitals-core/src/lib.rs` — `pub mod overview;`
  - Executor: implementer
  - After: 1.1
  - Check: `cargo test -p vitals-core --locked overview`
  - Commit: `test(core): pin the overview tones and attention`
- [x] **1.3 Compute the overview tones in the core** (D2, D3, D4)
  - Files: `crates/vitals-core/src/overview.rs` — the bodies of 1.2: the bars from `vitals_ipc::CPU_WARM_C` and
    `CPU_HOT_C`; `runners_seen` reads the JSON `alert_check` writes (`online`, `total`, `at`) with `serde_json`,
    without `unwrap`; no new threshold
  - Executor: implementer
  - After: 1.2
  - Check: `cargo test -p vitals-core --locked overview`
  - Commit: `feat(core): compute the overview tones and attention`
- [x] **1.4 Read the startup weights and Docker state without slow probes** (D4)
  - Files: `crates/vitals-core/src/startup/mod.rs` — `pub fn weight_of(approved: Option<&[u8]>, image: Option<&Path>,
    traces: &[Trace]) -> overview::StartupWeight`, the "on" and impact rule of `entry_of`, which now calls it (its
    behaviour unchanged); `crates/vitals-win/src/startup/mod.rs` — `pub fn weights() -> Vec<StartupWeight>`: the
    traces, `listed_of`, `approved`, `image_of`, `weight_of`, with no `verify` and no `company`;
    `crates/vitals-win/src/runners.rs` — `pub fn is_docker_running() -> bool`, the `Docker Desktop.exe` test now in
    `alert_check::watch_runners`; `src-tauri/src/alert_check.rs` — `watch_runners` calls it
  - Executor: implementer
  - After: 1.3
  - Check: `cargo test -p vitals-core --locked startup`
  - Commit: `feat(win): read startup weights and Docker state cheaply`
- [x] **1.5 Pin the overview command, its permission and its wire shape** (D1, D7)
  - Files: `src-tauri/tests/capabilities.rs` — `allow-overview` added to the expected set;
    `crates/vitals-ipc/tests/contract_paths.rs` — `(command::OVERVIEW, "overview")` in `PINNED` (49), `Overview`
    imported from the crate root (`type_ends_with`), and in `shared_values_keep_their_numbers` `CPU_WARM_C` 85.0,
    `CPU_HOT_C` 95.0, `GPU_WARM_C` 80.0, `GPU_HOT_C` 90.0; `crates/vitals-ipc/src/overview.rs` — a `#[cfg(test)]`
    module. It has `is_attention` (Ok false, Todo false, Warn true, Danger true) and
    `overview_serializes_exactly_and_reads_back`, whose fixture is: errors `Err{kind: Storage, message: "locked"}`,
    disks `Ok{volume: C, 250, 75, tone Ok}`, runners `None`, sensors `Ok{None, None}`, startup `Ok{3, 2, 1, Warn}`,
    updates `Ok{0, false, None, true, None}`, network `Ok{None, None}`, optimize `Ok{2, 1, 3, Todo}`, attention
    `[Startup]`. Its JSON is exactly
    `{"errors":{"Err":{"kind":"storage","message":"locked"}},"disks":{"Ok":{"volume":{"letter":"C","freeBytes":250,"usedPct":75},"tone":"ok"}},"runners":null,"sensors":{"Ok":{"sample":null,"tone":null}},"startup":{"Ok":{"listed":3,"starting":2,"heavy":1,"tone":"warn"}},"updates":{"Ok":{"pending":0,"isBusy":false,"checkedAt":null,"noWinget":true,"tone":null}},"network":{"Ok":{"internet":null,"tone":null}},"optimize":{"Ok":{"todo":2,"held":1,"offered":3,"tone":"todo"}},"attention":["startup"]}`
  - Executor: implementer
  - Risk: critical — it pins a new permission of the window
  - After: 1.1
  - Check: `cargo test -p vitals-ipc --locked`, `cargo test -p vitals --locked --test capabilities`
  - Commit: `test(app): pin the overview command and its permission`
- [x] **1.6 Add the overview command** (D1, D3, D4)
  - Files: `src-tauri/src/commands/overview.rs` — create: `#[tauri::command(async)] pub fn overview(state:
    State<'_, AppState>) -> Overview`. It gathers the eight sources of D4 in `std::thread::scope`, each into its part
    through `vitals_core::overview`. `runners` is `None` when `is_present()` is false. A join failure becomes
    `CommandErrorBody { kind: Io, message: "<part> stopped" }`. `attention` is `attention_of` over the `Ok` parts in
    module order. It holds no rule of its own; `#[cfg(not(windows))]` gives empty startup weights and the optimizer's
    `only_on_windows` error; `src-tauri/src/commands/mod.rs` — `pub mod overview;`,
    `impl From<&CommandError> for CommandErrorBody`, with `Serialize` going through it; `src-tauri/src/lib.rs` —
    `commands::overview::overview` in `generate_handler!`, and `fresh_runners` and `fresh_sensor_sample` use
    `vitals_core::overview::{runners_seen, is_fresh}` in place of their own `FRESH_SECONDS` and JSON reading;
    `crates/vitals-ipc/src/lib.rs` — `OVERVIEW` in `command::ALL`, in the order of `generate_handler!`;
    `src-tauri/capabilities/default.json` — `allow-overview`, nothing broader; the step gate `cargo xtask check`
    confirms the contract, the handler, the build script and the capability agree
  - Executor: implementer
  - Risk: critical — adds a permission to the window's capability
  - After: 1.3, 1.4, 1.5
  - Check: `cargo test -p vitals-ipc --locked`, `cargo test -p vitals --locked --test capabilities`
  - Commit: `feat(app): add the overview command`
- [x] **1.7 Pin the overview tiles read from the one answer** (D6, D7)
  - Files: `crates/vitals-ui/src/views/overview.rs` — next to today's code, which stays used until 1.8, add the stubs
    `pub fn screen_of(answer: Option<Result<&Overview, &'static str>>, locale: Locale) -> OverviewView` and
    `pub fn part_text(body: &CommandErrorBody, locale: Locale) -> &'static str`, each
    `unimplemented!("overview view: {args:?}")`. Tests port today's tile cases to parts, with the same readings and
    hints: "12" / "Crash-like events in 30 days: 0"; "50.0 GB" / "Used 75 %"; "71 °C" / "GPU 55 °C"; "30 %" /
    "RAM used 41 %"; "2" / "1 with high impact"; "12.0 ms" / "loss 0 % · jitter 1.5 ms"; "2" /
    "1 of 3 base settings hold"; runners "2/2" with the hint "Docker is running", "—" with
    "Not checked: Docker is off" or "Not checked yet". Tones map Ok→Ok, Todo→Accent, Warn→Warn, Danger→Danger, and
    the words are OK, To do, Attention, Problem (ru: В норме, К применению, Внимание, Проблема). `None` → Loading;
    `Err` → Error; every present part `Err` → Error with the first part's text; two parts `Err` →
    `Partial { failed: 2, message: "2 sections did not answer" }`; `runners: None` → seven tiles without Runners; tiles
    in `Module::ALL` order; an empty part (no history, no volume, no sample, no startup entry, no winget, no network
    sample) → `TileView::Empty`
  - Executor: implementer
  - After: 1.1
  - Check: `cargo test -p vitals-ui --locked views::overview`
  - Commit: `test(ui): pin the overview tiles of the one answer`
- [x] **1.8 Switch the Overview to the one command** (D1, D5, D6)
  - Files: `crates/vitals-ui/src/views/overview.rs` — the bodies of 1.7; remove the eight `*_tile` functions,
    `overview_view`, `answered`, `drives_tone`, `used_percent`, `SENSORS_FRESH_SECONDS` and their tests (their cases
    now live in `vitals_core::overview` and the tests of 1.7); `tone_word` takes the UI `Tone` with Accent → `tone_todo`;
    `crates/vitals-ui/src/ui/overview.rs` — one `LocalResource` of `command::OVERVIEW`, no `set_interval`, no
    `set_timeout`, the nine resources gone, Retry refetches it; the markup, classes and keyed `<For>` stay as they are;
    `crates/vitals-ui/src/texts.rs` — `OverviewPage` gains `tone_todo` ("К применению" / "To do"),
    `runners_docker_on` ("Docker запущен" / "Docker is running"), `runners_docker_off` ("Не проверялись: Docker
    выключен" / "Not checked: Docker is off"), `runners_not_checked` ("Ещё не проверялись" / "Not checked yet") and
    `updates_busy` ("winget работает…" / "winget is working…"); the updates hint when idle reuses `updates.checked`
    and `updates.never_checked`; `crates/vitals-ui/src/ipc.rs` — `pub fn IpcError::from_body(body:
    &CommandErrorBody) -> Self`, the mapping `from_rejection` already does; `crates/vitals-ui/src/views/sensors.rs` —
    `cpu_tone` private, now that only its module calls it; `crates/vitals-ui/src/views/network.rs` — `probe_tone`
    private, for the same reason. `celsius`, `percent`, `probe_value` and `probe_hint` stay `pub(crate)`: the tiles
    format with them. `runners_view`, `updates_view`, `default_checks`, `CHART_KINDS` and `value_of` stay, used by
    their sections
  - Executor: implementer
  - After: 1.6, 1.7
  - Check: `cargo test -p vitals-ui --locked`
  - Commit: `feat(ui): read the overview from the one command`
- [x] **1.9 Walk the phase 1 page and measure idle** (D6, D8)
  - Files: `docs/perf-baseline.md` — a section "Overview on one command, 2026-12-..": the `measure.ps1` table (start
    cold and median, private working set, idle CPU over 60 s) against 63 ms / 100.6 MB, and the line in "Cause and
    fix" that says the tile re-reads every 60 s now says it reads on open only
  - Executor: session
  - Check: `cargo test --locked -p vitals-ui views::overview`, then the CDP recipe of `docs/known-issues.md`
    (`additionalBrowserArgs` for this run only, a scratch `WEBVIEW2_USER_DATA_FOLDER`, `cargo tauri dev`). Wrap
    `window.__TAURI__.core.invoke` to count calls and to hold or replace the `overview` answer (D8). From Settings
    open `/` and see loading, ready, partial and all failed in ru and en, dark and light, with screenshots. Count the
    calls over 120 s, then revert the `tauri.conf.json` line. Then `cargo tauri build`, `cargo xtask budgets` and
    `powershell -NoProfile -File scripts/measure.ps1`
  - Commit: `docs(perf): measure idle with the overview on one command`

## Phase 2 — the verdict view (after phase 1 is merged)

No design round comes first (the owner, 2026-12-22): the markup, classes, styles and icons follow
`docs/design/window-spec.json` and the components the window already has, and the owner corrects the page in the running
panel. Out of phase 2: any change to the core or the contract; the answer of phase 1 already carries the
tones and the attention list.

- [x] **2.1 Pin the verdict view model** (D3, D9, D10)
  - Files: `crates/vitals-ui/src/views/overview.rs` — next to today's `screen_of`, which stays used until 2.2, add
    `Verdict { AllOk, Attention(usize), Partial }`, `Board { verdict: Verdict, banner: Option<String>, attention:
    Vec<TileCard>, calm: Vec<TileCard> }` and the stubs `pub fn board_of(overview: &Overview, locale: Locale) -> Board`
    and `pub fn verdict_text(verdict: Verdict, locale: Locale) -> String`, each `unimplemented!`. Tests: no attention
    and none failed → `AllOk`, no banner, `attention` empty, `calm` in `Module::ALL` order; attention `[disks, errors,
    startup]` → `Attention(3)`, `attention` in that order and `calm` without them; one part failed and no attention →
    `Partial`, the banner "1 section did not answer", the failed tile in `calm`; one failed with attention →
    `Attention(n)` and the banner; disks `Ok` with a volume and no tone → `Partial`, no banner, the disks hint
    "Used 75 % · drive health unknown"; disks `Ok` with no volume → `Partial`; updates never checked, runners with
    Docker off, sensors without a sample, each with no tone → still `AllOk`; a Todo → still `AllOk`; `runners: None` →
    seven tiles. `verdict_text` in ru for 1, 2, 5, 11, 21, 22: "1 раздел требует внимания", "2 раздела требуют
    внимания", "5 разделов требуют внимания", "11 разделов требуют внимания", "21 раздел требует внимания",
    "22 раздела требуют внимания"; in en "1 section needs attention", "2 sections need attention"; "Всё в порядке" /
    "All OK"; "Нет проблем в разделах, которые ответили" / "No problems in the sections that answered"
  - Executor: implementer
  - After: 1.8
  - Check: `cargo test -p vitals-ui --locked views::overview`
  - Commit: `test(ui): pin the overview verdict`
- [x] **2.2 Draw the verdict, the attention tiles and Refresh in the window's style** (D9, D10)
  - Files: `crates/vitals-ui/src/views/overview.rs` — the bodies of 2.1; `OverviewView` becomes `Loading`, `Error`,
    `Ready(Board)`, and the screen tests of phase 1 read the tiles from the board with the same expected values;
    `crates/vitals-ui/src/ui/overview.rs` — the verdict (`role="status"`), the attention grid under its heading, the
    calm grid, both of the `Tile` that stands today, and in the page header the Refresh `button`, `disabled` and
    `aria-busy` while the one call runs, Retry held by the same flag; no timer; `crates/vitals-ui/src/texts.rs` —
    `verdict_ok`, `verdict_attention: fn(usize) -> String`, `verdict_partial`, `attention_title`, `calm_title`,
    `disks_health_unknown` and `refresh`, ru and en; `crates/vitals-ui/styles/_overview.scss` — the verdict on tokens;
    `crates/vitals-ui/src/ui/icons.rs` — only if the verdict needs a glyph that is not there
  - Executor: session
  - After: 2.1
  - Check: `cargo test -p vitals-ui --locked`, then the page at `/` in the dev panel
    (`VITALS_E2E_ROOT` on a scratch folder) against `docs/design/window-spec.json`
  - Commit: `feat(ui): show the overview verdict and attention list`
- [x] **2.3 Walk the phase 2 page and measure idle again**
  - Files: `docs/perf-baseline.md` — the second `measure.ps1` table, after phase 2
  - Executor: session
  - Check: `cargo test --locked -p vitals-ui views::overview`, then the walk of 1.9 for the phase 2 criteria (the
    states and the unjudged drives in ru/en, dark/light, attention links open their sections, one `overview` call per
    Refresh press, none between). The dev panel starts with `VITALS_E2E_ROOT` on a scratch folder: its own database
    and no bot, so nothing reaches Telegram. Then `cargo tauri build`, `cargo xtask budgets` and `powershell -NoProfile -File scripts/measure.ps1`
  - Commit: `docs(perf): measure idle with the overview verdict`

## Test lane

- **Startup weights match the full listing** (1.4) — on a fixture of Run values, `StartupApproved` marks and a
  StartupInfo trace, `weights()` gives the same "on" and impact level per program as `overview()`. Files:
  `crates/vitals-win/src/startup/mod.rs`. Oracle: spec — `vitals_core::startup::entry_of` and the deviation
  "startup: the cost of a program is Windows' own trace" in `docs/deviations.md`

## After the merge

- This file is deleted once phase 2 is merged.
- Follow-up: `vitals_win::disks::physical_disks()` returns a `Result`, so a WMI failure is told apart from no drives
  (D9). Until then, with WMI down and C: under `DISK_MIN_GB`, the tile warns of the space and does not say that the
  drive health is unknown.

## Risks and questions

- **Q1 — answered 2026-12-13: updates Todo, startup stays Warn.** Updates and Startup make the verdict rarely "all OK".** Today any pending package and any high-impact startup
  program are Warn, and Warn is attention (decision 5). Options: (a) keep them Warn, the default of this plan; (b)
  make them Todo like Optimization, which never counts. Recommendation: (b) for updates, (a) for startup. Phase 1 keeps
  (a) for both until the owner says.
- **Q2 — answered 2026-12-13: free < `DISK_MIN_GB` → Warn.** A nearly full C: did not count. The disks tone reads only drive health, while the alerts warn below
  `vitals_core::alerts::DISK_MIN_GB` (50 GB). Options: (a) keep, the default; (b) free < `DISK_MIN_GB` → Warn, reusing
  the one bar. Recommendation: (b), as a one-line change to D2 before 1.2.
- **Q3 — answered 2026-12-13: accepted as is.** Runners are counted only while Docker Desktop runs. The cache is written by the alerts check, which watches
  runners only then, so with Docker off the tile says "Not checked: Docker is off". That holds even for a native runner
  in `C:\actions-runner`, which may be online. Options: (a) accept, the default; (b) let the check write the counts
  whatever Docker's state, which also changes when Telegram is told. Asking `gh` from the overview is ruled out by
  decision 2.
- **Q4 — accepted with the plan, 2026-12-13.** Rule shapes remain in three section views (`probe_tone` in Network, the drive health in Disks,
  `CHART_KINDS` for the crash-like sum in Errors). The numbers are shared (D5), but those rules are written twice until
  those pages are rebuilt in R. Confirm this is acceptable for the transition.
- Risk: `physical_disks()` (WMI) is the slowest source left without a cache. It runs in parallel and the window's
  deadline is 15 s; if the walk shows the page waiting on it, a cache in the collector is the follow-up.
- Risk: `window.__TAURI__.core` may not be writable. Then wrap it through `Object.defineProperty` on
  `window.__TAURI__`; failing that, a local edit of the `invoke` shim of `ipc.rs` for the walk only, never committed.
- Risk: `cargo test -p vitals` needs `crates/vitals-ui/dist` (`docs/known-issues.md`): `trunk build` in
  `crates/vitals-ui` first on a fresh checkout.
- Settled by D9: `physical_disks()` answers an empty list when WMI fails, so the disks part is `Ok` with no tone. The
  verdict must not say "all OK" while a part has no tone for a reason it cannot name: 2.1 pins that case.
- Risk: with the timer gone, a cold start may open on an empty sensors tile. The collector writes its first sample
  about a second after the window shows, and the old 5 s re-read is gone. Retry shows the sample in phase 1, and
  Refresh does in phase 2.
