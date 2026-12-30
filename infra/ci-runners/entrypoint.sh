#!/bin/sh
set -eu
umask 077

REPOSITORY_URL=https://github.com/Codexup5/vitals
RUNNER_NAME=OlegPC-vitals-linux
RUNNER_LABEL=vitals-linux
RUNNER_DIR=/home/runner
WORK_DIR=/home/runner/_work
CONFIG_DIR=/runner-config

register() {
  if [ -z "${RUNNER_TOKEN:-}" ]; then
    echo 'RUNNER_TOKEN is missing: nothing was registered' >&2
    exit 1
  fi
  ./config.sh --unattended --replace \
    --url "$REPOSITORY_URL" \
    --token "$RUNNER_TOKEN" \
    --name "$RUNNER_NAME" \
    --labels "$RUNNER_LABEL" \
    --work "$WORK_DIR"
  # .runner marks a registration: an old one goes first and the new one comes last
  rm -f "$CONFIG_DIR/.runner"
  cp .credentials .credentials_rsaparams "$CONFIG_DIR/"
  cp .runner "$CONFIG_DIR/"
}

start() {
  if [ ! -f "$CONFIG_DIR/.runner" ]; then
    cat >&2 <<'EOF'
The runner is not registered. From the repository root run:
RUNNER_TOKEN=$(gh api -X POST repos/Codexup5/vitals/actions/runners/registration-token --jq .token) \
  docker compose -f infra/ci-runners/compose.yaml run --rm -e RUNNER_TOKEN vitals-linux register
EOF
    exit 1
  fi
  cp "$CONFIG_DIR/.credentials" "$CONFIG_DIR/.credentials_rsaparams" "$CONFIG_DIR/.runner" "$RUNNER_DIR/"
  unset RUNNER_TOKEN
  # the jobs inherit the umask: only the credentials above are private
  umask 022
  exec ./run.sh
}

cd "$RUNNER_DIR"

case "$#:${1-}" in
  0:) start ;;
  1:register) register ;;
  *)
    echo 'usage: entrypoint.sh [register]' >&2
    exit 2
    ;;
esac
