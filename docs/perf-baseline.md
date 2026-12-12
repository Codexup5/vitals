# Performance baseline

Measured on 2026-12-07 on OLEGPC (24 logical cores, 64 GB), main at `30c9b6c` (v0.1 + 11a), before the UI rewrite
(UI-1) and the core restructure (C). The budgets made from these numbers are in the section Budgets below.

## Sizes — `cargo tauri build`

Release profile: `opt-level = "s"`, `lto = true`, `codegen-units = 1`, `strip = true` (`Cargo.toml`).

Since the budgets, the window crate alone is built with `opt-level = "z"` (`[profile.release.package.vitals-ui]` in
`Cargo.toml`): WebView2 compiles the `.wasm` on every start, so its size outweighs its speed, and the 2 MiB budget
below is measured on that build. The sizes in this table are from before it, with `"s"` for the window too.

| What                                            |                   Size |
| ----------------------------------------------- | ---------------------: |
| `target/release/vitals.exe` (window embedded)   | 8 248 320 B (7.87 MiB) |
| NSIS installer `Vitals_0.1.0_x64-setup.exe`     | 3 529 789 B (3.37 MiB) |
| window `.wasm` (`crates/vitals-ui/dist`)        | 1 872 326 B (1.79 MiB) |
| window `.wasm`, gzip -9                         |              684 958 B |
| window JS glue                                  |               54 422 B |
| window CSS (app + fonts)                        |               21 794 B |
| `crates/vitals-ui/dist` in all (fonts included) |                2.3 MiB |

## Start — process start → the main window exists

PowerShell `Start-Process` of `target\release\vitals.exe`, then UI Automation polled every 25 ms for a top-level window
of the process (the window is shown in `setup`, before the WebView paints). Five runs, the panel closed between them:

| Run      |  ms |
| -------- | --: |
| 1 (cold) | 317 |
| 2        | 174 |
| 3        | 127 |
| 4        | 139 |
| 5        | 111 |

Median 139 ms, cold 317 ms.

**Unchecked: the time to first content.** The same poll for a `Hyperlink` element of the WebView (the navigation)
found none within 30 s: the WebView2 tree did not expose the links to UI Automation that way. To measure in UI-1, with
a `performance.mark` read over CDP in the dev panel or a timestamp the window sends through `invoke`.

## Idle — the main window open on the first module, 5+ minutes after start

The process tree of `vitals.exe` (CIM `Win32_Process` parents), 7 processes: `vitals` and 6 `msedgewebview2`.

| What                                              |                       Value |
| ------------------------------------------------- | --------------------------: |
| Private working set, all 7                        |                     96.4 MB |
| of it `vitals.exe`                                |                     13.6 MB |
| Working set, all 7 (shared pages counted in each) |                    409.4 MB |
| CPU over 60 s, all 7                              | 16 ms (0.001 % of 24 cores) |

Private working set from `Win32_PerfFormattedData_PerfProc_Process.WorkingSetPrivate`; CPU from the change of
`TotalProcessorTime` over 60 s. The samplers of network and sensors and the collector ran as usual.

## Re-measured on 2026-12-13 — after UI-1 and the core restructure

Same machine, `chore/cleanup` at `1e86317` (main after C2), cold `cargo tauri build`, the method above through
`scripts/measure.ps1`. Since 2026-12-07 the panel also serves the local API on `127.0.0.1:8087`.

| What                            | 2026-12-07 | 2026-12-13 |     Change |
| ------------------------------- | ---------: | ---------: | ---------: |
| `vitals.exe`                    |  8 248 320 |  8 360 448 | +112 128 B |
| NSIS installer                  |  3 529 789 |  3 565 317 |  +35 528 B |
| window `.wasm` (`"z"` since)    |  1 872 326 |  1 758 572 | −113 754 B |
| Start, cold                     |     317 ms |     325 ms |      +8 ms |
| Start, median of 5              |     139 ms |     184 ms |     +45 ms |
| Idle private working set, all 7 |    96.4 MB |   119.7 MB |   +23.3 MB |
| of it `vitals.exe`              |    13.6 MB |    16.6 MB |    +3.0 MB |
| Idle CPU over 60 s, all 7       |      16 ms |     563 ms |    +547 ms |

Runs: 325 (cold), 186, 86, 184, 159 ms. Every number is within its budget, but three are regressions to look into, not
fixed here: the idle CPU (0.001 % → 0.039 % of 24 cores, 35 times the baseline), the idle private working set (0.3 MB
under the 120 MB budget) and the median start (+32 %). The cause is not established.

## Budgets

Gates, checked by `cargo xtask budgets` after `cargo tauri build` (CI job `budgets`, on every pull request):

- `vitals.exe` ≤ 9 MiB, the NSIS installer ≤ 4 MiB, the window `.wasm` ≤ 2 MiB raw.

Measured, not gated, by `scripts/measure.ps1` (the method above; read the result in review):

- window shown ≤ 400 ms cold;
- idle private working set ≤ 120 MB, idle CPU ≤ 0.1 % over 60 s.
