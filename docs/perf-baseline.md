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
under the 120 MB budget) and the median start (+32 %). The cause is not established. *Resolved for the CPU
and the memory, see the next section; the start is not a regression there.*

## Cause and fix, 2026-12-13

**Cause.** UI-1 made Overview the first screen, and its sensors tile asked `sensors_live` every 2 s. Each ask keeps the
core's live sampler running for 15 s more (`IDLE` in `vitals_core::sensors`), so it never stopped, and every live
sample starts `nvidia-smi.exe`, about 32 ms of CPU each. The old method snapshot the process tree once and never saw
those short-lived children. A 10 s poll was tried and did not help (1172 vs 1297 ms over 60 s): the sampler still never
stops between asks. The local API on 8087 and `vitals.exe` itself cost about 0 ms. The same poll also caused the
memory regression.

**Fix.** The tile reads the latest stored sample (cpu temperature or load, gpu temperature, RAM), at first through
`sensors_history { hours: 1 }` every 60 s; since the overview command (next section) it reads it once, when the page
opens, inside `overview`. Live sampling is left to the Sensors page.

**Method change in `scripts/measure.ps1`.** The panel is started suspended inside a Job Object, and the idle CPU comes
from the job's accounting, so exited children such as `nvidia-smi` count. The default settle is now 320 s, not 300 s:
the collector samples every 5 minutes (~600 ms of CPU, about 301 s after start), and a 300 s window caught that tick
or missed it by a second.

Release builds of the same tree, base `30c9b6c`, main before the fix, the fix. With settle 300 s (the window includes
the collector tick):

| Build        | Start median | Private working set |        Idle CPU over 60 s |
| ------------ | -----------: | ------------------: | ------------------------: |
| base 30c9b6c |        82 ms |            102.3 MB |                    641 ms |
| main         |        50 ms |   120.4 MB (over)   | 1609 ms (0.112 %, over)   |
| fix          |        51 ms |            102.3 MB |                    891 ms |

With the new default, settle 320 s (no collector tick in the window):

| Build        | Start cold | Start median | Private working set |       Idle CPU over 60 s |
| ------------ | ---------: | -----------: | ------------------: | -----------------------: |
| base 30c9b6c |     125 ms |        49 ms |            101.7 MB |                     0 ms |
| main         |     283 ms |       102 ms |   120.2 MB (over)   | 1516 ms (0.105 %, over)  |
| fix          |     143 ms |        56 ms |            100.6 MB |     63 ms (0.004 %)      |

A window at 60–120 s, no tick: base 47 and 78 ms, fix 109 and 78 ms. The exact 0 ms of base above is one quiet
minute, not its typical cost.

In the running panel the fix starts no process in 60 s on Overview; the Sensors page still starts processes, `nvidia-smi`
among them (18 in 20 s), so live sampling works there.

Conclusions: the memory and CPU regressions came from the live poll, and the fix is back to the baseline. The start runs
disagree with each other (main faster than base at settle 300 s, slower at 320 s), and the fix starts as fast as the
base in both, so no start regression is left to chase. The 563 ms of the re-measure was mostly
the collector tick plus the live poll. The collector tick, about 600 ms every 5 minutes, is the panel's own cost and
stays; replacing `nvidia-smi` with NVML is on the roadmap (P5).

## Overview on one command, 2026-12-13

`feat/overview-page` at `3d810d5`: the Overview page makes one call, `overview`, on open and on Retry, with no timer;
the nine calls and the 60 s sensors re-read are gone. Same machine, `cargo tauri build`, then `scripts/measure.ps1`
with its defaults (5 starts, settle 320 s, CPU over 60 s), against the fix of the previous section.

| What                            |              Fix |   Overview, one call |     Change |
| ------------------------------- | ---------------: | -------------------: | ---------: |
| Start, cold                     |           143 ms |               165 ms |     +22 ms |
| Start, median of 5              |            56 ms |                49 ms |      −7 ms |
| Idle private working set, all 7 |         100.6 MB |              96.7 MB |    −3.9 MB |
| of it `vitals.exe`              |                — |              13.9 MB |            |
| Idle CPU over 60 s, all 7       |  63 ms (0.004 %) |       0 ms (0.000 %) |     −63 ms |
| `vitals.exe`                    |                — |          8 395 264 B |            |
| NSIS installer                  |                — |          3 576 408 B |            |
| window `.wasm`                  |                — |          1 750 405 B |            |

Runs: 165 (cold), 49, 53, 49, 44 ms. Every number is within its budget (`cargo xtask budgets` green). The 0 ms is one
quiet minute, as with base `30c9b6c` above, not a promise of zero; the point is that the open Overview adds nothing.

In the dev panel, an invoke counter put in over CDP and the page entered from Settings: one `overview` and no other
call in 120 s; Retry after a failed answer makes one more `overview`.

## Overview with the verdict, 2026-12-22

`feat/overview-verdict` at `0da681a`: the verdict, the attention tiles and Refresh; still one `overview` call on open
and no timer. Same machine and method as the previous section, after `cargo tauri build`.

| What                            | Overview, one call | With the verdict |     Change |
| ------------------------------- | -----------------: | ---------------: | ---------: |
| Start, cold                     |             165 ms |           199 ms |     +34 ms |
| Start, median of 5              |              49 ms |            45 ms |      −4 ms |
| Idle private working set, all 7 |            96.7 MB |         106.3 MB |    +9.6 MB |
| of it `vitals.exe`              |            13.9 MB |          14.1 MB |    +0.2 MB |
| Idle CPU over 60 s, all 7       |     0 ms (0.000 %) |  63 ms (0.004 %) |     +63 ms |
| `vitals.exe`                    |        8 395 264 B |      8 412 672 B |  +17 408 B |
| NSIS installer                  |        3 576 408 B |      3 585 782 B |   +9 374 B |
| window `.wasm`                  |        1 750 405 B |      1 772 002 B |  +21 597 B |

Runs: 199 (cold), 130, 45, 45, 40 ms. Every number is within its budget (`cargo xtask budgets` green). The idle memory
is one run: the growth is in the WebView2 processes, not in `vitals.exe`, and its cause was not looked for.

In the dev panel, an invoke counter put in over CDP: one `overview` and no other call in 120 s on the open page; one
more per press of Refresh, and none for a press while a call runs.

## Overview in the dot-screen design, 2026-12-28

`feat/overview-pixel` at `c8c5f1a`: the page around the verdict, the dot charts, the menu values, Onest and Handjet
instead of Golos and Unbounded; still one `overview` call on open and no timer. Same machine, after `cargo tauri build`.

| What                            | With the verdict | Dot-screen design |     Change |
| ------------------------------- | ---------------: | ----------------: | ---------: |
| Start, cold                     |           199 ms |            172 ms |     −27 ms |
| Start, median of 5              |            45 ms |             72 ms |     +27 ms |
| Idle private working set, all 7 |         106.3 MB |          105.3 MB |    −1.0 MB |
| of it `vitals.exe`              |          14.1 MB |           14.8 MB |    +0.7 MB |
| Idle CPU over 60 s, all 7       |  63 ms (0.004 %) |   63 ms (0.004 %) |       0 ms |
| `vitals.exe`                    |      8 412 672 B |       8 263 680 B | −148 992 B |
| NSIS installer                  |      3 585 782 B |       3 424 558 B | −161 224 B |
| window `.wasm`                  |      1 772 002 B |       1 856 177 B |  +84 175 B |

Runs: 172 (cold), 86, 52, 72, 70 ms. Every number is within its budget (`cargo xtask budgets` green). The start and the
idle cost were measured at `405d140` (`fix/own-winget-row`), which adds one filter of the winget list. The median start
grew by 27 ms; its cause was not looked for.

## Budgets

Gates, checked by `cargo xtask budgets` after `cargo tauri build` (CI job `budgets`, on every pull request):

- `vitals.exe` ≤ 9 MiB, the NSIS installer ≤ 4 MiB, the window `.wasm` ≤ 2 MiB raw.

Measured, not gated, by `scripts/measure.ps1` (the Job Object method of 2026-12-13, not the first one; read the result
in review):

- window shown ≤ 400 ms cold;
- idle private working set ≤ 120 MB, idle CPU ≤ 0.1 % over 60 s.
