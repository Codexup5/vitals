# The CI runner

The CI of Vitals runs in one Linux container on the owner's PC, `infra/ci-runners`. Vitals is a Windows app, so the
container builds for `x86_64-pc-windows-msvc` with cargo-xwin, runs the tests in Wine and makes the installer with NSIS.

| Job       | What differs from a run on Windows                                                       |
| --------- | ---------------------------------------------------------------------------------------- |
| `verify`  | clippy and the tests go through `cargo xwin … --target x86_64-pc-windows-msvc`           |
| `budgets` | `cargo tauri build --runner cargo-xwin`; the artifacts are in the folder of the target   |
| `audit`   | nothing                                                                                  |
| `commits` | nothing                                                                                  |

**Wine is not Windows.** A test green in Wine can still fail on the real system, so `kit-verify` on the PC stays the
check before a pull request. The build that is installed or released is made on Windows, and the job `budgets` measures
the one of the container: run `cargo tauri build` and `cargo xtask budgets` on the PC before it is installed or released.

## The first start

From the main checkout (a worktree is deleted later):

```bash
(cd infra/ci-runners && docker buildx build --provenance=false \
  --output type=image,name=vitals-ci-runner:local,compression=zstd,compression-level=3,unpack=true .)
RUNNER_TOKEN=$(gh api -X POST repos/Codexup5/vitals/actions/runners/registration-token --jq .token) \
  docker compose -f infra/ci-runners/compose.yaml run --rm -e RUNNER_TOKEN vitals-linux register
docker compose -f infra/ci-runners/compose.yaml up -d --no-build
gh api repos/Codexup5/vitals/actions/runners --jq '.runners[] | .name + " " + .status'
```

Only when `OlegPC-vitals-linux` is `online`: `gh variable set CI_RUNNER --body vitals-linux`. Before that every job would
wait in the queue with no error.

The token lives an hour and is needed once: the registration is kept in the `vitals-ci-config` volume. After that the
container starts with Docker Desktop.

## Update

The versions are the `ARG` lines of the Dockerfile. Every file it downloads is checked against the sha256 beside it, so a
version and its sum change together; the Wine packages are checked by the pinned key of WineHQ. `RUST_VERSION` follows the
Rust of the PC. Build the image again, then, while no job runs,
`docker compose -f infra/ci-runners/compose.yaml up -d --no-build`.

The Windows SDK is not pinned: cargo-xwin downloads the newest one into an empty `vitals-ci-tool-cache`.

## The volumes

| Volume                     | Holds                                                |
| -------------------------- | ---------------------------------------------------- |
| `vitals-ci-work`           | the work folder                                      |
| `vitals-ci-config`         | the registration                                     |
| `vitals-ci-tool-cache`     | the Rust build (`vitals-target`) and the Windows SDK |
| `vitals-ci-cargo-registry` | the downloaded crates                                |

To start from clean caches, while no job runs (the next run is cold):

```bash
docker compose -f infra/ci-runners/compose.yaml down
docker volume rm vitals-ci-work vitals-ci-tool-cache vitals-ci-cargo-registry
docker compose -f infra/ci-runners/compose.yaml up -d --no-build
```

Without `vitals-ci-config` the container restarts in a loop and says that it is not registered: `down`, then the
`register` and `up` commands of "The first start".

## Security

The repository is public, and a pull request runs its own code here. A job has no Docker socket, no sudo, no
capabilities and no folder of the PC, and it cannot change the tools of the image. It can read the registration of the
runner, which belongs to the same user, and change the caches that later jobs use. So:

- approve a run of a fork only after reading its diff;
- after a pull request that looks hostile, start from clean caches, delete the runner in Settings → Actions → Runners,
  remove `vitals-ci-config` and register again.
