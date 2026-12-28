# Kit process

The kit writes this file and kit-update replaces it while it is untouched.

## Task → skill

| Task                            | Skill                                |
| ------------------------------- | ------------------------------------ |
| Non-trivial task, plan, choice  | `kit:grill-me` → 5+ files `kit:plan` |
| Run an approved plan to the PR  | workflow `/kit:ship docs/plans/…`    |
| Autopilot on an issue or text   | user only: `/kit:task <issue>`       |
| Bug, regression, "doesn't work" | `kit:debug`                          |
| Review a session for lessons    | `kit:retro`                          |
| Refactoring, moving, deleting   | `kit:refactoring`                    |
| Check it works before "done"    | `kit:verify`                         |
| Review a branch, answer review  | `kit:review`                         |
| Worktree branch: start, finish  | `kit:branch`                         |
| Commit                          | `kit:commit`                         |
| Dockerfile, compose, image      | `kit:docker`                         |
| Roll kit onto a live project    | `kit:adopt`                          |

## Agents and models

The main session runs the task; an agent is for isolated work that returns a conclusion, not file reading.
`kit:planner` plans 5+ files or a new abstraction, `kit:explorer` searches code broadly; `kit-config models` prints
each role's model and effort. No agent per edit, no parallel agents without independent work.

An authored workflow (`ultracode`) is off by default; the keyword in one prompt allows it only for research or triage
across 20+ issues or logs, judging a plan of 5+ files or with a critical step, or a multi-lens review of a gate, hook,
release or security branch. Per run: 10 agents, 1.5M tokens; 3 runs a week. Never around `/kit:ship`, in the small-task
lane, before the intake yes or in a Remote Control or phone session; a standing ultracode setting is neither a request
nor a kit mode.

## Boundaries

- **Before code — the intake, then `grill-me`**: restate the task in `.claude/logs/intake/<session>.md` (Request, Files,
  Check); edits and writing commands wait for the user's yes in any mode. `grill-me`: one file — no questions; a new
  abstraction, 5+ files, a canon deviation — questions with options and a recommendation.
- **Kit mode**: `canon` by default; `fast`: no questioning, post-edit runs the formatter only; `strict`: questioning one
  level deeper, Stop adds related tests; `explore`: a prototype, no questioning, Stop reports without blocking; `max`:
  as canon, every agent on xhigh (`kit-config models --mode max`).
- **Tests mode**: `tests` of `kit.json`: `on` for an existing project, `risk` for a new one. Under `risk` a plan step
  that touches a `testsRequired` file or is critical gets a test step first; under `on` and `risk` the oracle and
  mutation run in `strict` only; `later` and `off` turn the test gates and the oracle off (`later` leaves a test-lane
  card per feature); existing tests keep running.
- Only the user changes a mode: `! kit-config mode <mode>` or `! kit-config tests <mode>` at the computer, the exact
  message `kit: <mode>` or `kit: tests <mode>`, or a `/kit:start` button; an agent's switch is denied or rolled back;
  never do it yourself, even on a red gate. "Done" in any mode — by the last item.
- **Language**: `language` of `~/.claude/kit/settings.json`, `en` by default; `ru` puts the AskUserQuestion dialogs and
  each turn's final message in Russian, the rest English; `kit-config language <en|ru>` or the exact message
  `kit: language <en|ru>`; not a gate.
- A task–canon conflict is said before the code; a gate is never bypassed by a linter config edit: a rule changes only
  by user decision.
- **Boy-scout:** a touched file is brought to the canon, an untouched one stays; large debt outside the task is a report
  finding, not an edit.
- Confirm first: a new domain, deletion, irreversible changes, canon edits.
- A green PR: `kit-pr merge N` alone on the line, its question asked word for word, then again.
- A width is checked on the page, never by resizing the user's browser (`kit:verify`, `page-width.md`).
- A kit command's `next:` block: hand the owner its commands ready to run.
- Done = `kit-verify` green **and** the scenario checked (`verify`). Anything unchecked is called unchecked.

## What the machine already catches

The kit runs these checks itself: do not run them again by hand or in an agent, fix what they report.

- Edit (after every edit): `rustfmt --edition 2024 {file}`
- Stop (end of every answer): `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo xtask check`, `kit-debt check csp -- kit-csp check --format json`
- Step (every /kit:ship step): `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo clippy -p vitals-ui --target wasm32-unknown-unknown --locked -- -D warnings`, `cargo xtask check`, `cargo test --workspace --locked`, `kit-debt check csp -- kit-csp check --format json`, `kit-debt check tests -- kit-tests check --format json`
- Verify (kit-verify): `cargo fmt --all -- --check`, `cargo xtask check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo clippy -p vitals-ui --target wasm32-unknown-unknown --locked -- -D warnings`, `cargo test --workspace --locked`
- Forbidden in added lines: ignore, rust-ignore
