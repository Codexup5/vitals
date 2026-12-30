## Idea

Vitals is a local health panel for a Windows PC: crashes and errors, disks and safe cleanup, updates, runners and
Docker, network, startup and services, sensors, and since v0.2 a reversible Windows optimizer. One small exe in Rust,
no account and no telemetry; the first user is the owner's PC, OLEGPC, and anyone can install it from Releases and adapt
it with Claude Code through `ADAPT.md`.

- **Errors and crashes**: days without a crash, BSODs, WHEA, GPU resets, app crashes, the minidumps.
- **Disks and cleanup**: volumes and health, a treemap, a whitelisted cleanup with a preview and a log.
- **Updates**: winget packages, the native tools for Windows Update and the GPU driver.
- **Runners and Docker**: self-hosted runners, containers, the Gaming and Coding modes.
- **Network**: latency, loss and jitter, the devices on the network, a speed test.
- **Startup and services**: what starts at sign-in, its cost and signature, off with a way back.
- **Sensors**: CPU, memory, NVIDIA, temperatures and fans from LibreHardwareMonitor.
- **Optimization**: Windows settings from a catalog in the exe, each with a journal and a revert.
- **Alerts and MCP**: Telegram through the user's own bot, the `pc-health` MCP server and a status line.

## Architecture

- **Window** (`crates/vitals-ui`): Leptos compiled to WebAssembly, one view model per screen in `views/`, texts in
  `texts.rs` (RU and EN), styles from DTCG tokens.
- **Contract** (`crates/vitals-ipc`): the command names and the types both sides compile; the window calls the core
  through `invoke`.
- **Core** (`crates/vitals-core`): the pure domain with `cargo test` next to it; the ports (what it needs from Windows
  and the database) are traits. No Windows API, no database, no `unsafe`.
- **Windows** (`crates/vitals-win`): the adapters of the ports: EventLog, registry, WMI, Win32, every started process
  and every `unsafe` block.
- **Store** (`crates/vitals-store`): SQLite, the schema and its migrations, the history import.
- **Commands** (`src-tauri/src/commands`): thin: check the arguments, call the core, map its error to a kind the
  window shows. `src-tauri` also holds the tray, `--elevated`, the collector, MCP and the local API.
- **The graph**: `vitals-ipc` <- `vitals-core` <- `vitals-win` and `vitals-store` <- `vitals` (`src-tauri`). Win and
  store never depend on each other; core depends on neither; `src-tauri/tests/layers.rs` pins it.
- **Storage**: SQLite and logs in `%APPDATA%\Vitals`, the only place personal data is written; migrations under
  `BEGIN IMMEDIATE`.
- **Background**: the tray icon and a collector every 5 minutes; a closed window frees its WebView2.
- **Elevation**: `vitals.exe --elevated <action>` under UAC for one action; it never writes the user's hive.

## How a task runs

1. **/kit:task** issue or text
2. **grill-me** questions until the task is clear
3. **planner** a plan with steps and checks
4. **/kit:ship** the steps, one by one
5. **verify** the gates are green
6. **reviewer** a review of the branch
7. **PR + retro** the pull request and the lessons
8. **merge** by you

## Decisions

- **Rust end to end.** Tauri 2 for the core; on 2026-10-27 the window moved from React to Leptos, so there is no Node in
  the project. Slint and egui were weighed and dropped: no HTML, weak screen-reader support.
- **No back end, no telemetry.** Only the user's Telegram and the Vitals update check may leave the PC; the network
  module's own probes are listed in `docs/deviations.md`.
- **Normal user, UAC per action.** "No" means the action does not run; nothing runs as admin in the background.
- **Cleanup by whitelist.** A preview first, links and junctions never followed, a busy file skipped, every clean
  logged; the invariants were `cargo test` cases before the first Clean button.
- **Sensors without a driver of its own.** LibreHardwareMonitor with PawnIO when the user runs it; HVCI is never
  touched.
- **A reversible optimizer.** Only what the catalog in the exe names, the old value journaled before the write, a revert
  for every change; built-in apps removed for the current user only.
- **CI on the owner's PC, in Docker.** One Linux container builds for Windows and runs the tests in Wine
  (`docs/ci-runners.md`); no paid GitHub minutes. `kit-verify` on real Windows stays the check before a pull request.

## Not doing

- Registry cleaners, "boosters" and aggressive debloat.
- Turning off the pagefile, Defender, HVCI or Microsoft services.
- Rebooting the PC or installing drivers.
- Overclocking advice.
- Telemetry, an account or a cloud back end.
- macOS and Linux for now.
