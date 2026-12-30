FROM ghcr.io/actions/actions-runner:2.339.1@sha256:c42d2486c3e48af611257202bf1616cceaa916d5b56d5a1c84a5a138d206e84f

# the PC and the runner check with the same Rust: a newer clippy may bring new lints
ARG RUST_VERSION=1.100.0
ARG RUSTUP_VERSION=1.29.4
ARG WINE_VERSION=12.0~rc2~noble-1
ARG TRUNK_VERSION=0.21.14
ARG TAURI_CLI_VERSION=2.13.1
ARG CARGO_XWIN_VERSION=0.25.0
ARG CARGO_AUDIT_VERSION=0.23.0

ENV RUNNER_TOOL_CACHE=/opt/hostedtoolcache \
    XWIN_CACHE_DIR=/opt/hostedtoolcache/xwin \
    RUSTUP_HOME=/opt/rust/rustup \
    CARGO_HOME=/opt/cargo \
    WINEDEBUG=-all \
    PATH=/opt/rust/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin

USER root

# clang, lld and llvm build and link for windows-msvc, Wine runs the tests, nsis makes the installer.
# libayatana-appindicator3-dev: the Tauri CLI looks for a tray library on a Linux host, even for a Windows target.
# The folders are made here so that a new volume takes their owner.
RUN --mount=type=cache,id=vitals-ci-apt,target=/apt-cache,sharing=locked <<'SCRIPT'
set -eu
mkdir -p /apt-cache/archives/partial /apt-cache/lists/partial
apt() {
  apt-get -o Dir::Cache::archives=/apt-cache/archives -o Dir::State::lists=/apt-cache/lists "$@"
}
dpkg --add-architecture i386
curl -fsSL https://dl.winehq.org/wine-builds/winehq.key -o /usr/share/keyrings/winehq.asc
echo 'd965d646defe94b3dfba6d5b4406900ac6c81065428bf9d9303ad7a72ee8d1b8  /usr/share/keyrings/winehq.asc' | sha256sum -c -
echo 'deb [signed-by=/usr/share/keyrings/winehq.asc] https://dl.winehq.org/wine-builds/ubuntu/ noble main' \
  > /etc/apt/sources.list.d/winehq.list
apt update
apt install -y --no-install-recommends \
  build-essential clang lld llvm nsis libayatana-appindicator3-dev \
  "winehq-staging=$WINE_VERSION" "wine-staging=$WINE_VERSION" \
  "wine-staging-amd64=$WINE_VERSION" "wine-staging-i386:i386=$WINE_VERSION"
install -d -m 700 -o runner -g runner /runner-config
install -d -o runner -g runner /opt/hostedtoolcache /opt/cargo /opt/cargo/registry /home/runner/_work
SCRIPT

# the tools belong to root: a job must not replace the cargo of the jobs after it
RUN <<'SCRIPT'
set -eu
bin=/opt/rust/bin
tmp=$(mktemp -d)
fetch() {
  curl -fsSL "$1" -o "$tmp/$3"
  echo "$2  $tmp/$3" | sha256sum -c -
}
github=https://github.com

fetch "https://static.rust-lang.org/rustup/archive/$RUSTUP_VERSION/x86_64-unknown-linux-gnu/rustup-init" \
  dd881cd289f588cae10e098b675fe77e2dc66cba7246a2ef2381f33a0f363c13 rustup-init
chmod +x "$tmp/rustup-init"
CARGO_HOME=/opt/rust "$tmp/rustup-init" -y --no-modify-path --profile minimal --default-toolchain "$RUST_VERSION" \
  -c clippy -c rustfmt -t x86_64-pc-windows-msvc -t wasm32-unknown-unknown

fetch "$github/trunk-rs/trunk/releases/download/v$TRUNK_VERSION/trunk-x86_64-unknown-linux-gnu.tar.gz" \
  f2b4680cd239693a646a2795e4633c625328d7b2a044fbe749fa3a2fe9e7036b trunk.tgz
tar xzf "$tmp/trunk.tgz" -C "$bin" trunk

fetch "$github/tauri-apps/tauri/releases/download/tauri-cli-v$TAURI_CLI_VERSION/cargo-tauri-x86_64-unknown-linux-gnu.tgz" \
  a7ce5f42f83c7c6d943b64497969a36d496ca7a10f5be1c4e231e4c29684a245 tauri.tgz
tar xzf "$tmp/tauri.tgz" -C "$bin" cargo-tauri

xwin=cargo-xwin-v$CARGO_XWIN_VERSION.x86_64-unknown-linux-musl.tar.gz
fetch "$github/rust-cross/cargo-xwin/releases/download/v$CARGO_XWIN_VERSION/$xwin" \
  0f09f9df77889309550cf868f38172b3adc103f6509078c1130c145fc3016a85 xwin.tgz
tar xzf "$tmp/xwin.tgz" -C "$bin" cargo-xwin

audit=cargo-audit-x86_64-unknown-linux-gnu-v$CARGO_AUDIT_VERSION
fetch "$github/rustsec/rustsec/releases/download/cargo-audit%2Fv$CARGO_AUDIT_VERSION/$audit.tgz" \
  b77993532b253fcbf550996d7716465ec3d734d4e74e7f87bfb65a19add0fb59 audit.tgz
tar xzf "$tmp/audit.tgz" -C "$bin" --strip-components=1 "$audit/cargo-audit"

chown -R root:root /opt/rust
chmod -R a+rX /opt/rust
rm -rf "$tmp"
SCRIPT

# the SDK for arm64 doubles the first unpacking, and Vitals is x64 only
ENV XWIN_ARCH=x86_64

USER runner

RUN wineboot -i && wineserver -w

COPY --chmod=755 entrypoint.sh /usr/local/bin/entrypoint.sh

ENTRYPOINT ["/usr/local/bin/entrypoint.sh"]
