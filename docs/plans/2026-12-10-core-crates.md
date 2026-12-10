# Plan: split the Vitals core into vitals-core, vitals-win and vitals-store, wired by src-tauri (C1, issue #35)

Branch `refactor/35-core-crates`. Done means every Acceptance criterion holds. Each step is its own commit, and its step
gates are green after it, except a test step, whose tests may stay red until the next step; `kit-verify` runs once at
the end of the run. A step is a coherent chunk of work — one behaviour with every file it needs, not one file — and a
plan has at most 20 steps. The file is deleted after the merge.

Base: `main` with PR #46 (the local API, `feat/local-api`) merged. The plan reads the code of that branch; no step starts
before the merge.

## Acceptance

- The workspace members are `src-tauri`, `crates/vitals-ipc`, `crates/vitals-ui`, `crates/vitals-core`, `crates/vitals-win`, `crates/vitals-store` and `xtask`; `vitals-core` depends on none of `windows`, `wmi`, `rusqlite`, `tauri`, `vitals-win`, `vitals-store`; `vitals-store` on none of `windows`, `wmi`, `tauri`, `vitals-win`; `vitals-win` on none of `rusqlite`, `tauri`, `vitals-store`; `src-tauri` on none of `windows`, `wmi`, `rusqlite`. Oracle: spec — issue #35 and the owner's decisions of 2026-12-10 (D1)
- `unsafe` exists only under `crates/vitals-win/src`: `vitals-core`, `vitals-store` and `src-tauri` carry `#![forbid(unsafe_code)]`, and no source of theirs names `std::os::windows`, `Command::new`, `windows::Win32` or `wmi::`. Oracle: spec — issue #35 ("vitals-win: all `unsafe` and Windows API") and D2
- alerts, optimize and services reach the database only through `vitals_core::store::Settings`, `vitals_core::optimize::Journal` and `vitals_core::services::ServiceChanges`, which `vitals_store::Storage` implements; no file of `crates/vitals-core` or `crates/vitals-win` names `vitals_store` or `rusqlite`. Oracle: spec — the owner's decision of 2026-12-10: ports are traits in vitals-core, implemented by win and store, wired in src-tauri
- `src-tauri/src` holds only `main.rs`, `lib.rs`, `app_paths.rs`, `logging.rs`, `collector.rs`, `alert_check.rs`, `tray.rs`, `elevated/mod.rs`, `commands/`, `mcp/` and `local_api/`. Oracle: spec — issue #35 ("src-tauri: commands, tray, `--elevated`") and the owner's list of 2026-12-10
- Nothing the window or another program sees changes: `git diff main -- crates/vitals-ipc crates/vitals-ui src-tauri/capabilities src-tauri/tauri.conf.json` is empty after the last step. Oracle: spec — `CLAUDE.md` "One contract" and the owner's "no behaviour change"
- `cargo test --workspace --locked` runs at least 248 tests: the 245 `#[test]` functions of `src-tauri` counted on `feat/local-api` 605dd3c on 2026-12-10, the two pins of step 2 and at least one guard of step 1; none is lost in a move. Oracle: fixture — the count written here (recounted on `main` before step 1 if #46 changed after 605dd3c)
- A database of an installed panel opens unchanged: a fresh `vitals.db` migrates to `PRAGMA user_version` 9 with exactly the tables `events`, `days`, `snapshots`, `scans`, `net_samples`, `devices`, `service_changes`, `settings`, `sensor_samples`, `optimize_runs`, `optimize_changes` and the indexes `events_day`, `events_time`, `optimize_changes_run` (the names of `sqlite_master` that do not start with `sqlite_`). Oracle: fixture — the schema of the released panel, written here
- `vitals.exe --elevated <action>` knows exactly the actions `clean-windows-temp`, `startup-approve`, `service-start` and `optimize-apply`; any other name (`format-c`, `optimize`, `Clean-Windows-Temp`, an empty one) ends with a failure exit code and runs nothing. Oracle: spec — the brief §1 p.10 and the four action names written here
- In `cargo tauri dev` the window opens on `/` and each section shows its data as on `main` before step 1: walk `/` (the eight tiles), `/errors` (the chart and the week's events), `/disks` (volumes, drive health, the scan starts), `/runners`, `/sensors` (the live tiles move), `/startup` (programs and services), `/updates`, `/network` (adapters, latency, devices), `/optimize` (the catalog rows and their states) and `/settings` (alerts, autostart, Claude); no section shows an error state, and the tray menu opens a section. Oracle: design — the routes of `vitals_ipc::Section::path` and the window of `main` before step 1
- With the panel running, `GET http://127.0.0.1:8087/api/v1/health` answers 200 with `{"status":"ok","version":"0.1.0"}`, `GET /api/v1/snapshot` answers an `ApiSnapshot` with the volumes, and `GET /api/v1/live` streams `event: live` frames about every two seconds. Oracle: spec — docs/local-api.md
- `vitals.exe --status` prints one status line and exits 0 while the panel's database exists. Oracle: spec — docs/deviations.md, the row "`mcp`: the status line is a command"

## Decisions and trade-offs

- **D1 The crate graph.** `vitals-ipc` ← `vitals-core` ← `vitals-win` and `vitals-store` ← `vitals` (`src-tauri`). Win
  and store never depend on each other; core depends on neither. Cargo enforces it (a missing dependency does not
  compile) and `src-tauri/tests/layers.rs` pins it, like `src-tauri/tests/capabilities.rs` pins the permissions. The
  owner's decision of 2026-12-10, issue #35.
- **D2 What may live where.** `vitals-core`: types, pure functions, error enums, ports, and the domain logic over them;
  plain `std` is allowed (`std::fs`, `std::net`, `std::env`, threads), so the dump listing, `LibreHardwareMonitor` on
  127.0.0.1, the startup traces and `.lnk` files and the alerts log stay domain code. Never in core: the `windows` and
  `wmi` crates, `rusqlite`, `tauri`, `unsafe` (`#![forbid(unsafe_code)]`), any `std::os::windows` extension, any
  started process (`std::process::Command`). `vitals-win`: the `windows` and `wmi` crates, every `unsafe`, every
  `std::os::windows` extension (file attributes, `CREATE_NO_WINDOW`, share modes), every process the panel starts
  (console tools through `process::output`, Explorer, the GPU tool, the UAC launch), and the orchestration that only
  combines those (`startup::set_enabled`, `services::change`, the elevated `perform` functions). `vitals-store`:
  `rusqlite`, the schema, the queries, the import of `health.json`, the impls of the storage ports. `src-tauri`: the
  Tauri builder, commands, tray, the `--elevated` dispatch, collector, the alerts check, mcp, local_api, logging,
  app_paths. Alternatives: `std::fs` behind ports as well (a file-system port for dumps, traces, the log) — rejected,
  a fake would test less than the temp-folder tests do today (KISS); started processes in core — rejected, the issue
  puts the Windows-facing work in win and `CREATE_NO_WINDOW` is a `std::os::windows` extension.
- **D3 cleanup and scan go to vitals-win whole.** They read NTFS attributes through `std::os::windows` (junctions are
  links, `FILE_ATTRIBUTE_DIRECTORY`), run pnpm, npm and docker, and clean `C:\Windows\Temp` under UAC; their brief §3
  invariant tests (a junction made by `mklink /J`, a busy file held with share mode 0) need real NTFS and move with
  them unchanged. Alternative: cleanup in core over three ports (`FileKinds`, `Console`, `Elevate`) — rejected: the
  junction tests could not run in core (core cannot dev-depend on win: a second copy of core breaks the trait impls)
  and the guard would be split from the deletion it guards (KISS, the canon's "safety of actions" in one place).
- **D4 Where each file goes**, by the step that moves it; paths without a root are under `src-tauri/src/`. Step 4:
  `process.rs`, `legacy.rs`, `shell.rs` → `crates/vitals-win/src/` under the same names; `instance/` →
  `crates/vitals-win/src/instance/`; `elevated/launch.rs` → `crates/vitals-win/src/elevated/mod.rs`;
  `elevated/windows.rs` → `crates/vitals-win/src/elevated/windows.rs`. Step 5: `events/mod.rs`, `events/xml.rs`,
  `events/fixtures/` → `crates/vitals-core/src/events/`; `system/mod.rs` → `crates/vitals-core/src/system.rs`;
  `dumps.rs` → `crates/vitals-core/src/dumps.rs`; `events/windows.rs` → `crates/vitals-win/src/events.rs`;
  `system/windows.rs` → `crates/vitals-win/src/system.rs`. Step 6: `trust/mod.rs` → `crates/vitals-core/src/trust.rs`;
  `disks/mod.rs` → `crates/vitals-core/src/disks.rs`; `runners/mod.rs`, `runners/mode.rs` →
  `crates/vitals-core/src/runners/`; `trust/windows.rs` → `crates/vitals-win/src/trust.rs`; `disks/windows.rs` →
  `crates/vitals-win/src/disks.rs`; `runners/source.rs` → `crates/vitals-win/src/runners.rs`. Step 8:
  `network/mod.rs`, `network/devices.rs` → `crates/vitals-core/src/network/`; `src-tauri/data/oui.tsv` →
  `crates/vitals-core/data/oui.tsv`; `sensors/mod.rs`, `sensors/lhm.rs` → `crates/vitals-core/src/sensors/`;
  `updates/mod.rs`, `updates/table.rs`, `updates/job.rs` → `crates/vitals-core/src/updates/`; `network/windows.rs` →
  `crates/vitals-win/src/network/mod.rs`; `network/speed.rs` → `crates/vitals-win/src/network/speed.rs` (the speed
  test runs curl); `sensors/windows.rs` → `crates/vitals-win/src/sensors.rs`; `updates/windows.rs` →
  `crates/vitals-win/src/updates/mod.rs`; `updates/winget.rs` → `crates/vitals-win/src/updates/winget.rs`. Step 10:
  `startup/mod.rs`, `startup/autostart.rs`, `startup/impact.rs`, `startup/shortcut.rs` →
  `crates/vitals-core/src/startup/`; `services/mod.rs` → `crates/vitals-core/src/services.rs`; `startup/windows.rs` →
  `crates/vitals-win/src/startup/mod.rs`; `startup/elevated.rs` → `crates/vitals-win/src/startup/elevated.rs`;
  `services/windows.rs` → `crates/vitals-win/src/services/mod.rs`; `services/elevated.rs` →
  `crates/vitals-win/src/services/elevated.rs`. Step 13: `alerts/mod.rs`, `alerts/telegram.rs`, `alerts/texts.rs` →
  `crates/vitals-core/src/alerts/`; `optimize/mod.rs`, `optimize/catalog.rs`, `optimize/plan.rs`, `optimize/apply.rs`,
  `optimize/elevated.rs` → `crates/vitals-core/src/optimize/`; `alerts/windows.rs` → `crates/vitals-win/src/alerts.rs`;
  `optimize/windows.rs` → `crates/vitals-win/src/optimize.rs`. Step 14: `cleanup/` → `crates/vitals-win/src/cleanup/`;
  `scan/` → `crates/vitals-win/src/scan/`. Step 15: `storage/mod.rs` → `crates/vitals-store/src/lib.rs` (it replaces
  the scaffold's file and takes its crate attributes at the top); the seven submodules of `storage/` →
  `crates/vitals-store/src/`; `import.rs` → `crates/vitals-store/src/import.rs`. Module names never change, so
  `crate::events::classify` becomes `vitals_core::events::classify` and `crate::events::windows::read_since` becomes
  `vitals_win::events::read_since`; a one-file domain is `x.rs` in its crate, a domain of several files a folder.
- **D5 The storage ports.** `vitals_core::store::StoreError` is `#[derive(Debug, thiserror::Error)] #[error("{0}")]
  pub struct StoreError(pub String)`; `impl From<StorageError> for StoreError` (next to `StorageError`, so in
  `vitals-store` after step 15) keeps the text byte for byte, and `commands::CommandError::Storage` holds a
  `StoreError` with its message and kind unchanged. Ports, each implemented by `Storage` delegating to its inherent
  method of the same name with the error mapped: `vitals_core::store::Settings { fn setting(&self, key: &str) ->
  Result<Option<String>, StoreError>; }` for `alerts::read_state` and `alerts::is_sending`;
  `vitals_core::services::ServiceChanges` with `service_changes()`, `put_service_change(name, original, changed_at)`
  and `remove_service_change(name)` for the Windows side of services; `vitals_core::optimize::Journal` with
  `begin_optimize_run(time)`, `put_optimize_change(run, id, change)`, `drop_optimize_changes(rows)`,
  `mark_reverted(rows, time)` and `optimize_run(run)` for `apply` and `revert`; `StoredChange` and `StoredRun` move
  into `optimize`. A function takes `&impl Port`, as `runners::mode::to_gaming(&impl Stack)` does. The wiring
  (collector, commands, tray readings, the samplers, mcp, the alerts check) keeps the concrete `Storage`: a port
  exists only where core logic calls the database (YAGNI). The existing ports stay as they are: `optimize::Reader`,
  `Machine`, `AdminMachine`, `runners::mode::Stack`, `updates::job::Host`, `mcp::Tools`.
- **D6 Seam steps and move steps.** A seam step changes content in place in `src-tauri` (a function to another file, a
  port, a lifted call) and moves no file. A move step is `git mv` plus only what the new place forces: `mod` lines and
  `use` paths, `pub(crate)` or private → `pub` for an item another crate now reads, `#[derive(Debug)]` for a newly
  exported type, dependencies copied with the exact spec `src-tauri/Cargo.toml` has today (version and features),
  `Cargo.lock`. A move never edits a function body. After a manifest change run `cargo check --workspace` once
  without `--locked` to refresh `Cargo.lock`, then the gates with `--locked`. The template's rule and the owner's.
- **D7 Lints of the new library crates.** Exported items wake `clippy::must_use_candidate` and
  `clippy::missing_errors_doc` (pedantic), which never fired on the private modules of `src-tauri`. Each new `lib.rs`
  carries `#![allow(clippy::must_use_candidate, clippy::missing_errors_doc, reason = "…")]`, the precedent of
  `crates/vitals-ui/src/lib.rs` (its only caller is the panel); `vitals-core` and `vitals-store` add
  `#![forbid(unsafe_code)]`; `vitals-win` keeps the workspace `deny` and the `#![allow(unsafe_code, reason)]` each
  Windows file already has (canon §3). Every other lint is fixed in code; no `Cargo.toml` lint changes. Alternative:
  `#[must_use]` and an `# Errors` section on several hundred items — churn without a reader.
- **D8 cfg(windows).** A moved module keeps the `#[cfg(windows)]` its old `mod windows;` line had, now on its `mod`
  line in `crates/vitals-win/src/lib.rs`. The three `#[cfg(not(windows))]` stubs a seam would leave without a home
  (`services::read_one`, `startup::apply`, `optimize::elevated::run`) are deleted in their seam: they never compile on
  Windows, and `src-tauri` builds nowhere else today (`start_panel` calls `system::windows::ui_language_is_russian`
  without a cfg). Every other stub moves with its file unchanged.
- **D9 Files that travel with code.** `src-tauri/data/oui.tsv` goes with `network/devices.rs` (its `include_str!`) and
  `cargo xtask oui` writes the new path; the event fixtures go with `events/xml.rs`; `tempfile` is copied as a
  dev-dependency to each crate whose tests use it.
- **D10 No behaviour change.** No command, event, SQL statement, schema, wire type, text, log line or exit code
  changes; `crates/vitals-ipc` is untouched. The only test rewrite: the nine `optimize::apply` tests leave
  `Storage::in_memory()` for an in-memory fake `Journal` with the same asserts; the journal's SQL keeps its six tests
  in `storage/optimize.rs`.

**Out of scope:** plan C2 — `vitals-ipc` in modules per domain, one permission per command (#38), the size budgets of
`docs/perf-baseline.md` in `cargo xtask` and CI, the edits of `.claude/rules/rust.md` (its layout still names
`src-tauri` paths until C2, accepted), `[profile.dev] debug`.

## Steps

- [x] **1 Scaffold the three crates and the layer guard** (D1, D2, D7)
  - Files: `Cargo.toml` — members gain the three crates, nothing else; `crates/vitals-core/` — create: a manifest
    with the package fields taken from the workspace as vitals-ipc has them, workspace lints and the dependency
    vitals-ipc, and a lib.rs with the crate doc, forbid(unsafe_code) and the allow of D7; `crates/vitals-win/` —
    create: a manifest (vitals-core, vitals-ipc) and a lib.rs with the doc and the allow of D7;
    `crates/vitals-store/` — create: a manifest (vitals-core, vitals-ipc) and a lib.rs with the doc, forbid and
    allow; `src-tauri/Cargo.toml` — depends on the three by path; `src-tauri/tests/layers.rs` — create: reads the
    three manifests as text (the keys of the dependencies tables, target tables included) and asserts the forbidden
    dependencies of Acceptance item 1 for core, store and win, that the lib.rs of core and store forbid unsafe_code,
    and that no .rs file under the src folders of core and store contains std::os::windows, Command::new,
    windows::Win32 or wmi::; `Cargo.lock`
  - Executor: implementer
  - Check: `cargo test -p vitals --test layers --locked`
  - Commit: `build(core): add the vitals-core, vitals-win and vitals-store crates`
- [x] **2 Pin the database schema and the admin actions** (D10)
  - Files: `src-tauri/src/storage/schema.rs` — a test: a fresh in-memory database after migrate has user_version 9
    and exactly the tables and indexes of Acceptance item 7, the names written in the test, not read from
    MIGRATIONS; `src-tauri/src/elevated/mod.rs` — a test: action_of is Some for exactly the four names of Acceptance
    item 8 and None for format-c, optimize, Clean-Windows-Temp and an empty name, and handle with the arguments
    vitals.exe --elevated format-c returns an exit code without reading a request
  - Executor: implementer
  - After: none
  - Check: `cargo test -p vitals --lib --locked storage::schema`, `cargo test -p vitals --lib --locked elevated`
  - Commit: `test(core): pin the database schema and the admin actions`
- [x] **3 Seam the UAC launcher, Explorer and the storage types** (D2, D6, D10)
  - Files: `src-tauri/src/` — elevated/mod.rs keeps handle and action_of; a new elevated/launch.rs takes FLAG,
    ElevatedError, run with its non-Windows stub and the mod windows line, and the callers of run use
    crate::elevated::launch; a new shell.rs holds reveal(path) (a folder opens, a file is selected with /select,),
    open(target) (the ms-settings: and ms-windows-store: targets) and start(exe), each the same explorer.exe or exe
    spawn as today, returning std::io::Result; reveal_minidump, reveal_path and open_update_tool of commands call
    them; DiskFree and Snapshot move from storage/mod.rs to system/mod.rs, PLAIN_ERROR from storage/queries.rs to
    events/mod.rs, BsodTime from storage/queries.rs to dumps.rs, and storage imports them from there
  - Executor: implementer
  - Risk: critical — the UAC launcher of every admin action (permissions) is cut out of the dispatch
  - Check: `cargo test -p vitals --lib --locked elevated`, `cargo test -p vitals --lib --locked storage`
  - Commit: `refactor(core): seam the UAC launcher, Explorer and storage types`
- [x] **4 Move the process runner, the UAC launcher, the instance and Explorer to vitals-win** (D2, D4, D6, D8)
  - Files: `src-tauri/src/` — the moves of step 4 in D4, and every caller of crate::process, crate::elevated::launch,
    crate::instance, crate::legacy and crate::shell switches to vitals_win (alerts, cleanup, commands, network,
    optimize, runners, sensors, services, startup, updates, lib.rs); `crates/vitals-win/` — lib.rs declares process,
    legacy, shell, instance and elevated; the manifest copies windows, serde, serde_json, thiserror and tracing;
    `Cargo.lock`
  - Executor: implementer
  - Risk: critical — the UAC launch of the admin actions (permissions) moves to another crate
  - Check: `cargo test -p vitals-win --locked`, `cargo test -p vitals --lib --locked elevated`, `cargo test -p vitals --test layers --locked`
  - Commit: `refactor(win): move the process runner, UAC launcher and instance`
- [x] **5 Move events, system and dumps into the crates** (D4, D6, D9)
  - Files: `src-tauri/src/` — the moves of step 5 in D4; the collector, storage, import, commands, mcp, lib.rs and
    the Windows files that read system::windows switch paths; `crates/vitals-core/` — lib.rs declares events, system
    and dumps; the manifest copies chrono, quick-xml, serde, serde_json, thiserror and tracing; `crates/vitals-win/` —
    lib.rs declares events and system; the manifest copies wmi and chrono; `Cargo.lock`
  - Executor: implementer
  - Check: `cargo test -p vitals-core --locked`, `cargo test -p vitals-win --locked`, `cargo test -p vitals --test layers --locked`
  - Commit: `refactor(core): move events, system and dumps into the crates`
- [x] **6 Move trust, disks and runners into the crates** (D4, D6)
  - Files: `src-tauri/src/` — the moves of step 6 in D4; startup, services, commands, mcp, local_api, lib.rs and the
    runner watch of alerts switch paths; `crates/vitals-core/` — lib.rs declares trust, disks and runners;
    `crates/vitals-win/` — lib.rs declares trust, disks and runners; the manifest copies tempfile as a
    dev-dependency; `Cargo.lock`
  - Executor: implementer
  - Check: `cargo test -p vitals-core --locked`, `cargo test -p vitals-win --locked`, `cargo test -p vitals --test layers --locked`
  - Commit: `refactor(core): move trust, disks and runners into the crates`
- [x] **7 Seam the network and sensors Windows calls** (D2, D6)
  - Files: `src-tauri/src/` — network::kind_of, network::adapters, network::sample and network::devices::scan move
    into network/windows.rs (pub, same bodies); network::devices::scan_and_store, which opens the database, moves to
    lib.rs as store_devices(db_path) for the network sampler and the devices_scan command; sensors::start_live moves
    into sensors/windows.rs; mcp, local_api and commands call the new places; ways_out, burst, probe_of, run_live and
    LiveSensors stay
  - Executor: implementer
  - Check: `cargo test -p vitals --lib --locked network`, `cargo test -p vitals --lib --locked sensors`
  - Commit: `refactor(core): seam the network and sensors Windows calls`
- [x] **8 Move network, sensors and updates into the crates** (D4, D6, D9)
  - Files: `src-tauri/src/` — the moves of step 8 in D4; commands, mcp, local_api, alerts and lib.rs switch paths;
    `src-tauri/data/oui.tsv` — moved into the data folder of vitals-core, the include_str of devices.rs follows;
    `xtask/src/main.rs` — the oui task writes the new folder; `crates/vitals-core/` — the data folder, and lib.rs
    declares network, sensors and updates; `crates/vitals-win/` — lib.rs declares network, sensors and updates;
    `Cargo.lock`
  - Executor: implementer
  - Check: `cargo test -p vitals-core --locked`, `cargo test -p vitals-win --locked`, `cargo test -p vitals --test layers --locked`
  - Commit: `refactor(core): move network, sensors and updates into the crates`
- [x] **9 Seam startup and services, add the ServiceChanges port** (D2, D5, D6, D8)
  - Files: `crates/vitals-core/` — create src/store.rs with StoreError (D5), declared in lib.rs, thiserror copied to
    the manifest; `src-tauri/src/` — startup::apply, startup::set_enabled and the re-exports of overview,
    autostart_status and set_autostart move into startup/windows.rs, the startup::apply stub is deleted, and
    startup/elevated.rs calls super::windows::apply; services/mod.rs defines ServiceChanges (D5) and
    ServiceError::Storage holds a StoreError; storage/mod.rs gets the From of StorageError for StoreError and
    storage/services.rs the impl of ServiceChanges; overview and read_one of services/windows.rs take an impl
    ServiceChanges, services::change moves there with the same body over the port, and the services::read_one stub is
    deleted; CommandError::Storage holds a StoreError (D5); commands/startup.rs calls the new places
  - Executor: implementer
  - Risk: critical — set_enabled and change start the admin actions of startup and services under UAC (permissions)
  - Check: `cargo test -p vitals --lib --locked startup`, `cargo test -p vitals --lib --locked services`, `cargo test -p vitals --lib --locked elevated`
  - Commit: `refactor(core): seam startup and services, add the ServiceChanges port`
- [x] **10 Move startup and services into the crates** (D4, D6)
  - Files: `src-tauri/src/` — the moves of step 10 in D4; elevated/mod.rs dispatches to the perform functions of
    vitals_win::startup::elevated and vitals_win::services::elevated; commands and storage switch paths;
    `crates/vitals-core/` — lib.rs declares startup and services; `crates/vitals-win/` — lib.rs declares startup and
    services; `Cargo.lock`
  - Executor: implementer
  - Risk: critical — the admin actions startup-approve and service-start move to vitals-win (permissions)
  - Check: `cargo test -p vitals-core --locked startup`, `cargo test -p vitals-core --locked services`, `cargo test -p vitals-win --locked`, `cargo test -p vitals --lib --locked elevated`
  - Commit: `refactor(core): move startup and services into the crates`
- [x] **11 Seam alerts, add the Settings port** (D2, D5, D6)
  - Files: `crates/vitals-core/` — src/store.rs gains Settings (D5); `src-tauri/src/` — storage/settings.rs
    implements Settings; alerts::read_state and alerts::is_sending take an impl Settings and carry StoreError in
    their errors; alerts::check, check_once, watch_runners and gigabytes move to a new alert_check.rs, which the
    collector loop of lib.rs calls; alerts::telegram::send moves into alerts/windows.rs next to the DPAPI bot, with
    its tests; commands/alerts.rs sends the test message through it
  - Executor: implementer
  - Check: `cargo test -p vitals --lib --locked alerts`
  - Commit: `refactor(core): seam alerts, add the Settings port`
- [x] **12 Seam optimize, add the Journal port** (D5, D6, D8, D10)
  - Files: `src-tauri/src/` — optimize/mod.rs defines Journal (D5), takes StoredChange and StoredRun from
    storage/optimize.rs, and OptimizeError::Storage holds a StoreError; storage/optimize.rs implements Journal; apply
    and revert of optimize/apply.rs take an impl Journal; the nine tests of optimize/apply.rs use a FakeJournal of
    their tests module that follows the rules of the SQL in storage/optimize.rs (read there: row and run ids, what
    dropping the last row of a run does, optimize_run of a dropped run) with the same asserts;
    optimize::elevated::perform and its Windows run move into optimize/windows.rs, the non-Windows run stub is
    deleted, and elevated/mod.rs dispatches optimize-apply there; commands/optimize.rs follows
  - Executor: implementer
  - Risk: critical — the journal is the revert of every registry write, and optimize-apply is an admin action under UAC (permissions)
  - Check: `cargo test -p vitals --lib --locked optimize`, `cargo test -p vitals --lib --locked elevated`
  - Commit: `refactor(core): seam optimize, add the Journal port`
- [x] **13 Move alerts and optimize into the crates** (D4, D6)
  - Files: `src-tauri/src/` — the moves of step 13 in D4; alert_check.rs, commands, storage, elevated/mod.rs and
    lib.rs switch paths; `crates/vitals-core/` — lib.rs declares alerts and optimize; `crates/vitals-win/` — lib.rs
    declares alerts and optimize; `kit.json` — in cyrillic.allow the path of alerts/texts.rs becomes its path in
    vitals-core, nothing else; `Cargo.lock`
  - Executor: implementer
  - Risk: critical — the check of every optimize-apply write and the journal move (permissions)
  - Check: `cargo test -p vitals-core --locked alerts`, `cargo test -p vitals-core --locked optimize`, `cargo test -p vitals-win --locked`, `cargo test -p vitals --lib --locked elevated`
  - Commit: `refactor(core): move alerts and optimize into the crates`
- [x] **14 Move cleanup and the home scan to vitals-win** (D3, D4, D6)
  - Files: `src-tauri/src/` — the moves of step 14 in D4; elevated/mod.rs dispatches clean-windows-temp to
    vitals_win::cleanup::elevated::perform; commands (AppState, the disks commands) and mcp switch paths;
    `crates/vitals-win/` — lib.rs declares cleanup and scan; `Cargo.lock`
  - Executor: implementer
  - Risk: critical — the deletion under the brief §3 invariants and the admin action clean-windows-temp move (permissions)
  - Check: `cargo test -p vitals-win --locked cleanup`, `cargo test -p vitals-win --locked scan`, `cargo test -p vitals --lib --locked elevated`
  - Commit: `refactor(win): move cleanup and the home scan into vitals-win`
- [x] **15 Move the SQLite storage and the import to vitals-store** (D4, D5, D6)
  - Files: `src-tauri/src/` — the moves of step 15 in D4; crate::storage paths become vitals_store paths in the
    collector, commands, mcp, the tray readings, alert_check.rs and lib.rs; `crates/vitals-store/` — lib.rs is the old
    storage/mod.rs under the attributes of D7 and declares the seven submodules and import; the manifest copies
    rusqlite, chrono, serde, serde_json, thiserror and tempfile (dev); `Cargo.lock`
  - Executor: implementer
  - Risk: critical — the schema migrations of every installed panel's database move to another crate
  - Check: `cargo test -p vitals-store --locked`, `cargo test -p vitals --test layers --locked`
  - Commit: `refactor(store): move SQLite storage and the import into vitals-store`
- [x] **16 Drop the Windows and SQLite crates from src-tauri** (D1, D2)
  - Files: `src-tauri/Cargo.toml` — drop windows, wmi, rusqlite, quick-xml, and tempfile when no test of src-tauri
    uses it; a use the compiler still finds moves to its crate by D2 first; `src-tauri/src/lib.rs` —
    forbid(unsafe_code); `src-tauri/tests/layers.rs` — src-tauri has none of windows, wmi, rusqlite, its lib.rs forbids
    unsafe_code, no .rs file under its src contains std::os::windows, Command::new, windows::Win32 or wmi::, windows
    and wmi appear in no manifest but the one of vitals-win, rusqlite in none but the one of vitals-store;
    `Cargo.lock`
  - Executor: implementer
  - Check: `cargo test -p vitals --test layers --locked`
  - Commit: `build(core): drop the Windows and SQLite crates from src-tauri`
- [ ] **17 Describe the crates and close roadmap row C1**
  - Files: `docs/deviations.md` — the oui row and the Cyrillic row name their new paths, and a new row says that
    rust.md §1 names src-tauri paths while the code lives in the three crates since C1, the canon edit landing with
    C2 (2026-12-10, the owner), and a row for D7: the three new crates allow `must_use_candidate` and
    `missing_errors_doc`, as `vitals-ui` does (2026-12-10, the owner); `docs/known-issues.md` — module paths that moved (trust::windows::version_text is now
    vitals_win::trust::version_text, and any other it names); `docs/blueprint.md` — Commands and Domains become the
    four crates of D1; `README.md` — the crate table gains vitals-core, vitals-win and vitals-store, and src-tauri
    reads "the Tauri app: commands, tray, --elevated, collector, MCP, local API"; `docs/plans/2026-12-07-roadmap.md`
    — row C becomes C1 (this plan, issue #35, status review) and C2 (vitals-ipc modules, #38, the budgets, the
    rust.md canon; status next), and the stage note of C follows
  - Executor: implementer
  - Check: `cargo test -p vitals --test layers --locked`
  - Commit: `docs(core): describe the crates and close roadmap row C1`

## Test lane

- **Storage ports round trip** (9, 11, 12, 15) — through `&impl Settings`, `&impl ServiceChanges` and `&impl Journal`, a
  `Storage` on a temp file returns what its inherent methods wrote, and a broken database arrives as a `StoreError`
  with the text of its `StorageError`. Files: `crates/vitals-store/tests/ports.rs`. Oracle: spec — D5 of this plan
- **Alerts state on a fake Settings** (11, 13) — `read_state` gives `last_check` = now − the first look-back when no state
  is stored, and `is_sending` is false until the setting reads `true` (sending is off by default during the week next
  to the old task). Files: `crates/vitals-core/src/alerts/mod.rs`. Oracle: spec — docs/deviations.md, the row
  "`alerts`: during the week next to the old task, nothing is sent"

## Risks and questions

- Approved by the owner on 2026-12-10: D3 (cleanup and the home scan whole into vitals-win), D7 (the lint allows,
  recorded in `docs/deviations.md` by step 17), D8 (the three `cfg(not(windows))` stubs deleted), and the two canon
  file edits: the root `Cargo.toml` (only `members`, step 1) and `kit.json` (only the `cyrillic.allow` path of
  `alerts/texts.rs`, step 13).
- `.claude/rules/rust.md` loads by `paths: src-tauri/**`, so its rules do not load on their own while the crates are
  edited. This is accepted until C2.
- #46 can still change before it merges. Re-read the local API and sensors code on `main` before step 7, and recount the
  245 tests before step 1.
