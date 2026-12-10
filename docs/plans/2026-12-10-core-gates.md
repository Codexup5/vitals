# Plan: split the IPC contract by domain and put the core under machine gates — one permission per command, size budgets

Branch `feat/35-core-gates`. Done means every Acceptance criterion holds. Each step is its own commit, and its step gates
are green after it, except a test step, whose tests may stay red until the next step; `kit-verify` runs once at the end
of the run. A step is a coherent chunk of work — one behaviour with every file it needs, not one file — and a plan has
at most 20 steps. The file is deleted after the merge.

Plan C2 of stage C (issues #35, #38; roadmap row C2). It starts after plan C1 (`docs/plans/2026-12-10-core-crates.md`)
has merged. C1 makes the members `src-tauri`, `crates/vitals-ipc`, `crates/vitals-ui`, `crates/vitals-core`,
`crates/vitals-win`, `crates/vitals-store` and `xtask`; leaves in `src-tauri/src` only `main.rs`, `lib.rs`,
`app_paths.rs`, `logging.rs`, `collector.rs`, `alert_check.rs`, `tray.rs`, `elevated/mod.rs`, `commands/`, `mcp/` and
`local_api/`, with `generate_handler!` still in `src-tauri/src/lib.rs`; leaves `crates/vitals-ipc`,
`src-tauri/capabilities` and `src-tauri/tauri.conf.json` untouched; and adds `src-tauri/tests/layers.rs`, the cargo-test
guard of the crate boundaries (forbidden dependencies, `#![forbid(unsafe_code)]` in core, store and src-tauri, no
`std::os::windows`, `Command::new`, `windows::Win32` or `wmi::` outside `vitals-win`). The local API (PR #46) is merged
before C1: its `local_api` module and the `ApiStatus`, `ApiHealth`, `ApiSnapshot` types are in `crates/vitals-ipc`.

## Acceptance

- The 48 command names the window calls are the same strings before and after the split of the contract, and every
  path the window and the core import from `vitals_ipc` (`vitals_ipc::Volume`, `vitals_ipc::command::X`,
  `vitals_ipc::event::NAVIGATE`, `vitals_ipc::local_api::PORT`) still resolves; no file of `crates/vitals-ui` changes.
  Oracle: fixture — `git show 6649da2:crates/vitals-ipc/src/lib.rs` (the `command` module of main before the plan) and
  the owner's decision 1 of 2026-12-10
- `crates/vitals-ipc/src` holds one module per domain (shell, events, disks, updates, runners, network, startup,
  alerts, claude, sensors, optimize, local_api), each with its command names as constants of its own `command` module;
  there is no `Command` trait. Oracle: spec — the owner's decision 1 of 2026-12-10
- The window's capability `src-tauri/capabilities/default.json` grants exactly the five `core:` permissions it has
  today plus one `allow-<command>` per command, 53 entries in all, where the id is `allow-` followed by the command name
  with every `_` turned into `-` (`scan_start` → `allow-scan-start`); the 48 ids are written out in D5. Oracle: formula —
  `autogenerate_command_permissions` of tauri-utils 2.9.3 (the version of `Cargo.lock`) applied to the 48 names of
  `vitals_ipc::command` at 6649da2; issue #38
- `cargo xtask check` fails, naming the command, when a command registered in `generate_handler!` is missing from
  `vitals_ipc::command::ALL` or from the capability, when the capability or `ALL` lists a command that is not
  registered, when a command is registered twice, or when `src-tauri/build.rs` does not feed `command::ALL` to the app
  manifest; it passes on the tree of this plan. Oracle: spec — issue #38 "a test or an xtask check that every registered
  command has its permission", the owner's decision 2; the probe values in D3
- In the running panel every screen loads its data and every command the window calls answers without a Tauri "not
  allowed" error: the permissions are not narrower than the window needs; `alerts_forget_bot`, `alerts_import_legacy`,
  `claude_connect` and `explorer_restart` are reported as unchecked live, covered by the permission check only.
  Oracle: spec — issue #38 and the owner's decision 2 ("the panel still works with every command"), the owner's answer
  of 2026-12-10 on the four commands
- `cargo xtask budgets` passes at exactly 9 437 184 B for `vitals.exe`, 4 194 304 B for the NSIS installer and
  2 097 152 B for the window `.wasm`, fails one byte over each, naming the artifact, its size and its budget, and fails
  on a missing artifact; it reads the target folder from `CARGO_TARGET_DIR` when set. Oracle: formula — the "Proposed
  budgets for stage C" of `docs/perf-baseline.md` (9, 4 and 2 MiB) × 1 048 576
- On the sizes of the baseline (8 248 320 B, 3 529 789 B, 1 872 326 B) `cargo xtask budgets` passes. Oracle: fixture —
  the "Sizes" table of `docs/perf-baseline.md`
- Every pull request runs a separate CI job `budgets` on the self-hosted runner that builds the release with
  `cargo tauri build` and then runs `cargo xtask budgets` against the same `CARGO_TARGET_DIR` as the other jobs.
  Oracle: spec — the owner's decision 3 of 2026-12-10
- `scripts/measure.ps1` starts the release exe, prints the cold and median time to the main window, the idle private
  working set and the idle CPU of the process tree against 400 ms, 120 MB and 0.1 %, and exits 0 whatever it finds;
  `docs/perf-baseline.md` says which budgets are gates and which are measured. Oracle: spec — the owner's decision 3
  and the method of `docs/perf-baseline.md`
- The dev profile of the workspace keeps line tables only (`debug = "line-tables-only"`). Oracle: spec — the owner's
  decision 4
- `.claude/rules/rust.md` covers the four crates in its `paths:` and its layout table, and names the machine check of
  each new rule: the crate boundaries and `unsafe` only in `vitals-win` — `src-tauri/tests/layers.rs` (`cargo test`);
  command = permission — `cargo xtask check`; the size budgets — `cargo xtask budgets` and the CI job `budgets`.
  `.claude/rules/ui.md` loads only for `crates/vitals-ui/**`, `crates/vitals-ipc/**` and `xtask/**`, and its `xtask`
  row names the new checks. `CLAUDE.md` lists `cargo xtask budgets`; row C2 of the roadmap names this plan. Oracle: spec —
  the owner's decision 5 and the owner's answers of 2026-12-10

## Decisions and trade-offs

- **D1 The contract split: a module per domain, re-exported at the root.** Each domain file of `crates/vitals-ipc/src`
  holds its types, its constants and a nested `pub mod command` with its command names; `lib.rs` keeps the crate doc and
  declares `pub mod <domain>;` and `pub use <domain>::*;` for every domain except `local_api`, which keeps its own path
  (`vitals_ipc::local_api::PORT`) and re-exports only `ApiStatus`, `ApiHealth`, `ApiSnapshot` at the root. The root
  keeps an explicit `pub mod command` that glob re-exports every domain's `command` module (an explicit item shadows the
  glob ones) and, from step 4, `ALL`. So `vitals_ipc::Volume` and `vitals_ipc::command::SCAN_START` compile unchanged
  and the window is not touched. The module map, items moved with their doc comments, derives, serde attributes and unit
  tests unchanged, a domain using another's type through `crate::`:
  - `shell.rs`: `event`, `Section`, `CommandErrorKind`, `CommandErrorBody`, `LogUiErrorArgs`, `LOG_UI_ERROR`;
  - `events.rs`: health overview and summary, `DayCounts`, `DayRow`, `FeedKind`, the feed, `Dump`, `EVENT_PAGE_SIZE`,
    `MAX_RANGE_DAYS`, and `HEALTH_OVERVIEW`, `HEALTH_EVENTS`, `MINIDUMPS`, `REVEAL_MINIDUMP`;
  - `disks.rs`: volumes, physical disks, the scan, the treemap, the cleanup;
  - `updates.rs`; `runners.rs` (runners, Docker, `Mode`); `network.rs` (adapters, probes, the speed test, devices);
  - `startup.rs`: startup entries, services, `ChangeOutcome`, autostart;
  - `alerts.rs`; `claude.rs`; `sensors.rs` (`MAX_SENSOR_HOURS`, readings, points); `optimize.rs`;
  - `local_api.rs`: its constants and its three types.

  Alternative: update the window's imports to `vitals_ipc::disks::command::…` — 13+ files of mechanical churn for no
  behaviour; the owner allowed either. No `Command` trait (the owner's decision 1, YAGNI).
- **D2 The app manifest is fed by the contract.** `src-tauri/build.rs` becomes `fn main() -> Result<(), Box<dyn
  std::error::Error>>` returning `tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
  tauri_build::AppManifest::new().commands(vitals_ipc::command::ALL)))?` (no `expect`: clippy lints the build script);
  `vitals-ipc.workspace = true` goes under `[build-dependencies]` of `src-tauri/Cargo.toml`. `command::ALL` is
  `pub const ALL: &[&str]`, the 48 constants in the order of `generate_handler!`. Checked against tauri-build 2.6.3:
  `AppManifest::commands(&'static [&'static str])` writes `permissions/autogenerated/<command>.toml` with `allow-<slug>`
  and `deny-<slug>`, the slug being the name with `_` → `-`; once an app manifest exists, Tauri refuses every app command
  the capability does not allow. Alternatives: a literal list in `build.rs` (a fourth copy of 48 names) or hand-written
  `permissions/*.toml` (the same, in TOML). DRY: the names stay where the window reads them.
- **D3 The permission check of `cargo xtask check` compares three lists.** `xtask/src/permissions.rs`:
  `pub struct Sources<'a> { pub handler: &'a str, pub build_script: &'a str, pub capability: &'a str }` and
  `pub fn problems(contract: &[&str], sources: &Sources<'_>) -> Result<Vec<String>, String>`. It takes the function
  names of `generate_handler!` (the text between `generate_handler![` and its `]`, split on commas, the last `::`
  segment of each), `contract` (`vitals_ipc::command::ALL`: xtask links `vitals-ipc`) and the colon-less entries of
  `permissions` in the capability (a string, or an object's `identifier`); `build_script` must contain `command::ALL`.
  `check()` in `xtask/src/main.rs` reads `src-tauri/src/lib.rs`, `src-tauri/build.rs` and
  `src-tauri/capabilities/default.json`. Handler names equal to `ALL` also prove each constant's value is its
  function's name, which nothing checked before. Probes (contract `["a_b", "c"]`, handler
  `generate_handler![commands::a_b, commands::disks::c]`, build script `….commands(vitals_ipc::command::ALL)`,
  capability `{"permissions": ["core:default", "allow-a-b", "allow-c"]}` unless a row says otherwise):
  - all as given → no finding; capability entry `{"identifier": "allow-c"}` as an object → no finding;
  - handler adds `commands::d` → one finding naming `d`; handler drops `c` → one naming `c`; handler lists `c` twice →
    one naming `c`;
  - capability drops `allow-c` → one naming `c` and `allow-c`; adds `allow-x` → one naming `allow-x`; adds `deny-c` →
    one naming `deny-c`;
  - build script without `command::ALL` → one naming `src-tauri/build.rs`;
  - capability text that is not JSON → `Err`; handler text without `generate_handler!` → `Err`.
- **D4 The generated permission files are not committed.** `src-tauri/permissions/autogenerated/` is rewritten by every
  build from `ALL`; `/permissions/autogenerated` goes to `src-tauri/.gitignore` next to `/gen/schemas`. KISS: one
  source.
- **D5 The capability test pins the 53 ids as literals.** `src-tauri/tests/capabilities.rs` keeps its two tests; the
  expected set of the second becomes the five `core:` permissions (`core:default`, `core:window:allow-minimize`,
  `core:window:allow-toggle-maximize`, `core:window:allow-close`, `core:window:allow-start-dragging`) and these 48,
  written out by hand, not through `ALL`, so the oracle does not come from the code under test: `allow-health-overview`,
  `allow-health-events`, `allow-minidumps`, `allow-reveal-minidump`, `allow-disks-overview`, `allow-scan-start`,
  `allow-scan-status`, `allow-reveal-path`, `allow-cleanup-preview`, `allow-cleanup-run`, `allow-updates-status`,
  `allow-updates-check`, `allow-updates-run`, `allow-updates-tools`, `allow-open-update-tool`, `allow-runners-present`,
  `allow-runners-overview`, `allow-mode-start`, `allow-mode-status`, `allow-network-overview`, `allow-network-probe`,
  `allow-speed-test-start`, `allow-speed-test-status`, `allow-devices-overview`, `allow-devices-scan`,
  `allow-startup-overview`, `allow-startup-set`, `allow-services-overview`, `allow-service-set`, `allow-alerts-status`,
  `allow-alerts-save-bot`, `allow-alerts-import-legacy`, `allow-alerts-forget-bot`, `allow-alerts-test`,
  `allow-alerts-set-sending`, `allow-claude-status`, `allow-claude-connect`, `allow-sensors-live`,
  `allow-sensors-history`, `allow-autostart-status`, `allow-autostart-set`, `allow-optimize-overview`,
  `allow-optimize-preview`, `allow-optimize-apply`, `allow-optimize-journal`, `allow-optimize-revert`,
  `allow-explorer-restart`, `allow-log-ui-error`. The test's name says every command has its own permission.
- **D6 Size budgets live in `xtask/src/budgets.rs`.** `pub const MIB: u64 = 1_048_576`, `EXE_BUDGET = 9 * MIB`,
  `INSTALLER_BUDGET = 4 * MIB`, `WASM_BUDGET = 2 * MIB`;
  `pub struct Measured { pub what: &'static str, pub bytes: Option<u64>, pub budget: u64 }`;
  `pub fn problems(measured: &[Measured]) -> Vec<String>`; `pub fn installer_file(product: &str, version: &str) ->
  String`; `pub fn target_dir(root: &Path, configured: Option<&str>) -> PathBuf`;
  `pub fn pick_wasm(names: &[String]) -> Result<String, String>`. The artifacts: `<target>/release/vitals.exe`;
  `<target>/release/bundle/nsis/<productName>_<version>_x64-setup.exe` with `productName` and `version` read from
  `src-tauri/tauri.conf.json` (the runner keeps the target folder, so older installers stay beside it); the one
  `*.wasm` of `crates/vitals-ui/dist`. `<target>` is `CARGO_TARGET_DIR` (joined to the repo root when relative) or
  `<root>/target`. The task `budgets` in `xtask/src/main.rs` prints one line per artifact with its size and budget to
  stderr (`print_stdout` is denied) and reports `problems`; it is not part of `check`, as it needs a release build.
  Probes: 9 437 184 / 4 194 304 / 2 097 152 → none; each + 1 → a finding naming the artifact and both numbers;
  `bytes: None` → a finding saying to run `cargo tauri build`; the baseline 8 248 320 / 3 529 789 / 1 872 326 → none;
  `installer_file("Vitals", "0.1.0") == "Vitals_0.1.0_x64-setup.exe"`; `target_dir(root, None)` → `root/target`, an
  absolute path → itself, `Some("tgt")` → `root/tgt`; `pick_wasm` of one `.wasm` among `.js` and `.css` names → it, of
  none or two → `Err`.
- **D7 The budgets CI job.** A job `budgets` in `.github/workflows/ci.yml`, after `commits`, run on pull requests only
  like `commits`: `runs-on: ${{ vars.CI_RUNNER || 'ubuntu-latest' }}`, `shell: bash` (no pnpm step),
  `timeout-minutes: 60`, checkout, the same `CARGO_TARGET_DIR=$RUNNER_TOOL_CACHE/vitals-target` line with its comment,
  the wasm target and Trunk as `verify` installs them plus the Tauri CLI when missing
  (`cargo tauri --version || cargo install tauri-cli --version ^2 --locked`), then `cargo tauri build -- --locked` and
  `cargo xtask budgets`. Separate from `verify` so a slow release build does not hold the quick gates.
- **D8 Start time and idle cost are measured, not gated: `scripts/measure.ps1`.** Windows PowerShell 5.1, the method of
  `docs/perf-baseline.md`: `Start-Process` of the release exe, UI Automation polled every 25 ms for a top-level window
  of the process; then one more start, a settle wait, the process tree from CIM `Win32_Process` parents, the private
  working set from `Win32_PerfFormattedData_PerfProc_Process.WorkingSetPrivate`, CPU from `TotalProcessorTime` over the
  window. `param()` first, then `[Console]::OutputEncoding = [Text.Encoding]::UTF8`. Parameters `-Exe` (default
  `$env:CARGO_TARGET_DIR\release\vitals.exe`, else `target\release\vitals.exe`), `-Runs 5`, `-SettleSeconds 300`,
  `-CpuSeconds 60`. It refuses to start when a `vitals` process already runs (it never stops the user's panel) and
  stops only the processes it started. The report: the start runs (cold first, then the median), the idle private
  working set (all processes, and `vitals.exe` alone), the idle CPU, each beside its budget (400 ms, 120 MB, 0.1 %) and
  the word `within` or `over`. MB is 10^6 B, as the baseline counts. Exit 0 always. An `xtask measure` would need Win32
  calls (`unsafe` outside `vitals-win`) or would only wrap this script. KISS.
- **D9 `[profile.dev] debug = "line-tables-only"`** in the root `Cargo.toml`, above `[profile.release]` (the owner's
  decision 4): backtraces keep file and line, the dev build and the target folder shrink.
- **D10 The canon text (step 11).** The crate boundaries are C1's `src-tauri/tests/layers.rs` (a cargo test over the
  manifests and sources), not an xtask check: the owner's answer of 2026-12-10, one guard instead of two (DRY).
  - `.claude/rules/rust.md`: `paths:` `src-tauri/**`, `crates/vitals-core/**`, `crates/vitals-win/**`,
    `crates/vitals-store/**`; the title and §0 say the core is four crates; §1 the layout table of the four crates as
    C1 built them (core: types, pure functions, error enums, ports, plain `std`; win: the `windows` and `wmi` crates,
    every `unsafe`, every `std::os::windows` extension, every started process; store: `rusqlite`, the schema, the
    queries, the port impls; src-tauri: the files listed in the header of this plan), and "a command added means its
    constant in `vitals_ipc` (and in `command::ALL`), its function in `generate_handler!` and its `allow-<command>` in
    `capabilities/default.json` — `cargo xtask check`"; §3 `unsafe` only in `crates/vitals-win`, each block with
    `// SAFETY:` — `src-tauri/tests/layers.rs` (`cargo test`), `#![forbid(unsafe_code)]` in core, store and src-tauri,
    the workspace lint; the forbidden dependencies of each crate — `src-tauri/tests/layers.rs`; §4 rows for the size
    budgets (`cargo xtask budgets`, CI job `budgets`) and the measured numbers (`scripts/measure.ps1`, review).
  - `.claude/rules/ui.md` (the owner's answer of 2026-12-10, option a): `paths:` `crates/vitals-ui/**`,
    `crates/vitals-ipc/**`, `xtask/**`; the `xtask` row of §1 reads "styles, tokens, the design and style checks, the
    command permission check, the size budgets, commit headers, the OUI data"; the `crates/vitals-ipc` row says the
    contract is a module per domain.
  - `CLAUDE.md`: `cargo xtask budgets` and `scripts/measure.ps1` in the command block, `cargo xtask check` described as
    the design and permission checks.
  - `docs/perf-baseline.md`: a "Budgets" section — exe, installer and `.wasm` are gates (`cargo xtask budgets`, CI
    `budgets`), start and idle are measured (`scripts/measure.ps1`); the "proposed" wording goes.
  - `docs/deviations.md`: the row C1 added (rust.md §1 names src-tauri paths until C2) is removed, as the canon now
    matches.
  - `docs/plans/2026-12-07-roadmap.md`: row C2's plan column names `2026-12-10-core-gates.md`; the stage note says the
    per-domain IPC was confirmed on 2026-12-10 (modules, no `Command` trait) and the size budgets are gates.
- **D11 The live walk (step 12)**, by the `vitals-live-check` recipe (CDP into the WebView2 of `cargo tauri dev`): open
  every section of the sidebar and see its data load with no "not allowed" in the console or a banner; press the
  harmless actions (updates check, disk scan, devices scan, speed test, network probe); invoke each command that takes
  arguments through `window.__TAURI__.core.invoke(name, {})` and see an argument error, not a "not allowed" one.
  `alerts_forget_bot`, `alerts_import_legacy`, `claude_connect` and `explorer_restart` change the PC and are not called
  live (the owner's answer of 2026-12-10): the walk reports them as unchecked, covered by the permission check only. A
  trap row goes to `docs/known-issues.md`: a call fails with "<command> not allowed" → the command is missing from
  `command::ALL` or `capabilities/default.json` → `cargo xtask check` names it.

**Out of scope:** the crate boundary guard (C1's `src-tauri/tests/layers.rs`); start time and idle RAM/CPU as gates
(measured only); the time to first content (still unchecked, as in the baseline); a `Command` trait or typed commands;
moving the window's imports to the domain paths; any change of the crates C1 creates.

## Steps

- [x] **1 Dev profile keeps line tables only** (D9)
  - Files: `Cargo.toml` — a dev profile with line tables only, above the release profile
  - Executor: implementer
  - After: none
  - Size: small
  - Check: `cargo check -p vitals-ipc --locked`
  - Commit: `build: keep only line tables in dev debug info`
- [x] **2 Pin the public paths and command names of the contract** (D1)
  - Files: `crates/vitals-ipc/tests/contract_paths.rs` — create: a table of the 48 command constants of the root
    command module against their string values at 6649da2; the navigate event, the page size 50, the range 366 days,
    the sensor history 720 hours and the local API port 8087; one import from the crate root per domain of the D1 map
    (Section, CommandErrorBody, LogUiErrorArgs, HealthOverview, EventPage, Dump, Volume, CleanupReport, UpdatesStatus,
    RunnersOverview, Mode, NetworkOverview, DevicesOverview, StartupOverview, ServicesOverview, AutostartStatus,
    AlertsStatus, ClaudeStatus, SensorsLive, OptimizeOverview, JournalRun, ApiHealth, ApiSnapshot) used in a trivial
    assertion each. Characterization: green now and after step 3
  - Executor: implementer
  - After: none
  - Check: `cargo test -p vitals-ipc --test contract_paths --locked`
  - Commit: `test(ipc): pin the command names and public paths`
- [x] **3 Split the contract into domain modules** (D1)
  - Files: `crates/vitals-ipc/src/` — lib.rs keeps the crate doc, the module and re-export lines and the root command
    module; one new file per domain of the D1 map. A move only: no item renamed, no value changed
  - Executor: implementer
  - After: 2
  - Check: `cargo test -p vitals-ipc --locked`
  - Commit: `refactor(ipc): split the contract into domain modules`
- [x] **4 List every command name in the contract** (D2)
  - Files: `crates/vitals-ipc/src/lib.rs` — ALL in the root command module, by D2;
    `crates/vitals-ipc/tests/contract_paths.rs` — a case: ALL holds exactly the 48 pinned names, each once
  - Executor: implementer
  - After: 3
  - Size: small
  - Check: `cargo test -p vitals-ipc --test contract_paths --locked`
  - Commit: `feat(ipc): list every command name in command::ALL`
- [x] **5 Probe the permission check and pin the capability** (D3, D5)
  - Files: `xtask/src/permissions.rs` — create: the types and the signature of D3, the body a stub that returns no
    finding, and the probes of D3 as table tests; `xtask/src/main.rs` — the module, check() reading the three files of
    D3 and adding the problems against the contract's ALL, the module doc naming the check; `xtask/Cargo.toml` — the
    vitals-ipc dependency; `Cargo.lock`; `src-tauri/tests/capabilities.rs` — the 53 ids of D5. Red until step 6
  - Executor: implementer
  - After: 4
  - Risk: critical — permissions: the oracle of what the window may call
  - Check: `cargo test -p xtask --locked permissions`, `cargo test -p vitals --test capabilities --locked`
  - Commit: `test(xtask): probe the command permission check`
- [x] **6 Grant each command its own permission** (D2, D3, D4)
  - Files: `xtask/src/permissions.rs` — the body by D3; `src-tauri/build.rs` — the app manifest by D2;
    `src-tauri/Cargo.toml` — vitals-ipc as a build dependency; `Cargo.lock`; `src-tauri/capabilities/default.json` —
    the 48 allow ids after the five core ones, the description saying each command has its own permission;
    `src-tauri/.gitignore` — the autogenerated permissions, by D4
  - Executor: implementer
  - After: 5
  - Risk: critical — permissions: the window loses every command the capability does not grant
  - Check: `cargo test -p xtask --locked permissions`, `cargo test -p vitals --test capabilities --locked`
  - Commit: `fix(core): grant each command its own permission`
- [x] **7 Probe the size budgets** (D6)
  - Files: `xtask/src/budgets.rs` — create: the constants, the type and the signatures of D6, stubs returning empty or
    the input unchanged, and the probes of D6 as table tests; `xtask/src/main.rs` — the module and the budgets task by
    D6, in the usage text and the module doc; `xtask/Cargo.toml` — the description names the permission check and the
    budgets
  - Executor: implementer
  - After: 6
  - Check: `cargo test -p xtask --locked budgets`
  - Commit: `test(xtask): probe the size budgets of the release`
- [x] **8 Fail the release artifacts over their budgets** (D6)
  - Files: `xtask/src/budgets.rs` — the bodies by D6
  - Executor: implementer
  - After: 7
  - Size: small
  - Check: `cargo test -p xtask --locked budgets`
  - Commit: `feat(xtask): fail release artifacts over their size budgets`
- [x] **9 Run the budgets on every pull request** (D7)
  - Files: `.github/workflows/ci.yml` — the budgets job by D7
  - Executor: session
  - After: 8
  - Check: `cargo test -p xtask --locked budgets`, then confirm with `cargo tauri build --help` that the arguments after
    `--` go to cargo (else drop `-- --locked` from the job), run `cargo tauri build -- --locked` and `cargo xtask budgets`
    in the terminal and see three lines within budget and exit 0; after the push, the `budgets` job of the PR runs on
    the self-hosted runner and is green
  - Commit: `ci: check the release size budgets on every pull request`
- [ ] **10 Measure start time and idle cost against the baseline** (D8)
  - Files: `scripts/measure.ps1` — create, by D8
  - Executor: session
  - After: 9
  - Check: `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/measure.ps1 -Runs 1 -SettleSeconds 10 -CpuSeconds 10`,
    then, with the release exe of step 9 and the panel closed, one run with the defaults: the numbers are of the order
    of the baseline (cold about 300 ms, private set about 100 MB) and the script exits 0
  - Commit: `feat(scripts): measure start time and idle cost of the panel`
- [ ] **11 Canon and docs: four crates, their checks, the budgets** (D10)
  - Files: `.claude/rules/rust.md` — by D10; `.claude/rules/ui.md` — paths and the xtask row by D10; `CLAUDE.md` — by
    D10; `docs/perf-baseline.md` — by D10; `docs/deviations.md` — C1's row about rust.md removed;
    `docs/plans/2026-12-07-roadmap.md` — row C2 by D10
  - Executor: implementer
  - After: 10
  - Check: `cargo test -p vitals --test layers --locked`, `cargo test -p xtask --locked`
  - Commit: `docs(canon): the four crates, their checks and the budgets`
- [ ] **12 Walk the panel with every command allowed** (D11)
  - Files: `docs/known-issues.md` — the trap row of D11
  - Executor: session
  - After: 11
  - Check: `cargo test -p vitals --test capabilities --locked`, then the walk of D11 in the running dev panel; a fix it
    needs goes back into step 6's files
  - Commit: `docs(known-issues): a command the capability does not grant`

## Risks and questions

- If C1 merges with a layout other than the one in the header (another home of `generate_handler!`, another file list
  in `src-tauri/src`), D3 reads the file C1 chose and D10 copies C1's layout; recheck the header against `main` before
  step 1.
