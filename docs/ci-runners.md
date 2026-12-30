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
check before a pull request, and the build that is installed or released is made on Windows.

## The first start

From the main checkout (`up` never from a worktree: its folder is deleted later):

```bash
(cd infra/ci-runners && docker buildx build --provenance=false \
  --output type=image,name=vitals-ci-runner:local,compression=zstd,compression-level=3,unpack=true .)
RUNNER_TOKEN=$(gh api -X POST repos/Codexup5/vitals/actions/runners/registration-token --jq .token) \
  docker compose -f infra/ci-runners/compose.yaml run --rm -e RUNNER_TOKEN vitals-linux register
docker compose -f infra/ci-runners/compose.yaml up -d --no-build
gh variable set CI_RUNNER --body vitals-linux
```

The token lives an hour and is needed once: the registration is kept in the `vitals-ci-config` volume. After that the
container starts with Docker Desktop.

## Update

The versions are the `ARG` lines of the Dockerfile; every download is checked against the sha256 beside it, so a version
and its sum change together. `RUST_VERSION` follows the Rust of the PC. Build the image again, then, while no job runs,
`docker compose -f infra/ci-runners/compose.yaml up -d --no-build`.

## The volumes

| Volume                     | Holds                                                    |
| -------------------------- | -------------------------------------------------------- |
| `vitals-ci-work`           | the work folder                                          |
| `vitals-ci-config`         | the registration; without it the runner registers again  |
| `vitals-ci-tool-cache`     | the Rust build (`vitals-target`) and the Windows SDK     |
| `vitals-ci-cargo-registry` | the downloaded crates                                    |

All but `vitals-ci-config` are safe to remove while the container is stopped: the next run is cold.
