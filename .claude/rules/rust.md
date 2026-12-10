---
paths:
  - 'src-tauri/**'
  - 'crates/vitals-core/**'
  - 'crates/vitals-win/**'
  - 'crates/vitals-store/**'
---

# Rust canon (the core: vitals-core, vitals-win, vitals-store, src-tauri)

The core of the panel is four crates. The window is Rust too since 2026-10-27; its canon is `ui.md`. Every rule below
names its machine check; a rule without one is checked by review.

## 0. The criterion

Architecture is the cost of the next change. A module of the panel (events, disks, updates…) is one Rust module of
`vitals-core` whose domain logic is testable without Windows, and a thin layer in `vitals-win` or `vitals-store` that
talks to Windows or to SQLite. The crate boundaries are pinned by `src-tauri/tests/layers.rs` (`cargo test`).

## 1. Layout

| Where                                   | What lives there                                                                                              |
| --------------------------------------- | ------------------------------------------------------------------------------------------------------------- |
| `crates/vitals-core`                    | types, pure functions, the error enums and the ports (traits): plain `std`, no Windows, no SQLite, no `tauri` |
| `crates/vitals-win`                     | the `windows` and `wmi` crates, every `unsafe` block, every `std::os::windows` extension, every started process |
| `crates/vitals-store`                   | `rusqlite`, the schema, the queries and the port impls of the database                                        |
| `src-tauri/src/main.rs`                 | `vitals_lib::run()` only                                                                                      |
| `src-tauri/src/lib.rs`                  | the Tauri builder: plugins, setup, window events, the command list (`generate_handler!`)                      |
| `src-tauri/src/commands/<domain>.rs`    | `#[tauri::command]` functions: argument check, a call into the core, the error mapped for the UI              |
| `src-tauri/src/tray.rs`, `app_paths.rs` | the tray icon and menu; `%APPDATA%\Vitals`, the only place the panel writes personal data                     |
| `src-tauri/src/logging.rs`              | the log file                                                                                                  |
| `src-tauri/src/collector.rs`, `alert_check.rs` | the background collector and the alert check                                                           |
| `src-tauri/src/elevated/mod.rs`         | `vitals.exe --elevated <action>`                                                                              |
| `src-tauri/src/mcp/`, `local_api/`      | the MCP server over stdio and the loopback HTTP listener                                                      |

A command is thin: no logic a test would need lives in it. A command added means its constant in `vitals_ipc` (and in
`command::ALL`), its function in `generate_handler!` and its `allow-<command>` in `capabilities/default.json`, nothing
broader than the command needs — `cargo xtask check`.

## 2. Errors

- One `thiserror` enum per domain; `?` up to the command, which turns it into a serializable error the UI shows by kind
  (`ui.md` §2 on the window side); the wire shape of the error is `vitals_ipc::CommandErrorBody`. `anyhow` is not used: the UI needs kinds, not text.
- No `unwrap`, `expect`, `panic!`, `todo!`, `dbg!` outside `#[cfg(test)]` (clippy: `unwrap_used`, `expect_used`,
  `panic`, `todo`, `dbg_macro` are deny). A fallible start-up path returns an error from `setup`, not a panic.
- Nothing prints to stdout (`print_stdout` deny); a diagnostic goes to stderr until the log file of stage 1.

## 3. Safety of actions

- `unsafe` only in `crates/vitals-win`, each block with a `// SAFETY:` comment: `src-tauri/tests/layers.rs`
  (`cargo test`), `#![forbid(unsafe_code)]` in core, store and src-tauri, the workspace lint (`unsafe_code` deny, clippy
  `undocumented_unsafe_blocks` deny; each Windows file of `vitals-win` allows the first with a reason).
- The forbidden dependencies of each crate (core: no `windows`, `wmi`, `rusqlite`, `tauri`; store: no `windows`,
  `wmi`, `tauri`; win: no `rusqlite`, `tauri`; src-tauri: no `windows`, `wmi`, `rusqlite`) and the source patterns
  outside `vitals-win` (`std::os::windows`, `Command::new`, `windows::Win32`, `wmi::`) — `src-tauri/tests/layers.rs`.
- The panel runs as a normal user. An admin action is `vitals.exe --elevated <action>` under UAC for that action only;
  a refusal means the action does not run (the brief, §1 p.10).
- Deleting files follows the brief §3; its invariants are `cargo test` cases before any "Clean" button ships: the
  canonical path stays inside an allowed root, links and junctions are never followed, preview and run share one
  snapshot, a busy file is skipped, every clean is logged to `cleanup-log.jsonl`.
- The optimizer changes only what the catalog compiled into the exe names; the old value is in the journal before
  the write, and every change has a revert. Built-in apps are removed for the current user only, never from the image
  and never one of the protected list; OneDrive only after its folder check. `--elevated` never writes HKCU: the user
  hive is written by the normal process.
- The panel never reboots the PC, never installs drivers, never touches HVCI, Defender, the pagefile or Microsoft
  services (the brief, §7).

## 4. Style and gates

| Rule                                                   | Checked by                                                                  |
| ------------------------------------------------------ | --------------------------------------------------------------------------- |
| rustfmt formatting                                     | `cargo fmt --all -- --check`                                                |
| clippy `pedantic` plus the deny list of the workspace  | `cargo clippy --workspace --all-targets --locked -- -D warnings`            |
| Domain logic has tests next to it (`#[cfg(test)] mod`) | `cargo test --workspace --locked`, review                                   |
| A lint is not silenced by a config edit                | review: an `#[allow]` names its reason, a `Cargo.toml` lint change is asked |
| The exe, the installer and the `.wasm` stay in their size budgets | `cargo xtask budgets` (CI job `budgets`)                           |
| Start time and idle cost stay in their budgets         | `scripts/measure.ps1`, review (measured, not gated)                         |

CI runs every gate of `ui.md` §5. Names: modules and functions snake_case, types PascalCase, a function is verb + noun;
empty words (`data`, `info`, `utils`, `manager`) are not names. A comment only for a non-obvious algorithm or a
workaround of an external limitation.
