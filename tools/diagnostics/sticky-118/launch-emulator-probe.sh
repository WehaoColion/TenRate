#!/usr/bin/env bash
set -euo pipefail
api=${1:?Expected Android API}
[[ "$api" == 35 || "$api" == 36 ]]
export ANDROID_SERIAL="$(adb -e get-serialno | tr -d '\r')"
export APKSIGNER="$ANDROID_HOME/build-tools/35.0.0/apksigner"
test -x "$APKSIGNER"
mkdir -p "$PWD/sticky-118-evidence"
export TMPDIR="$PWD/sticky-118-evidence"
exec bash tools/diagnostics/sticky-118/run-sticky-118.sh "$PWD" "$RUNNER_TEMP/tenrate-118-signed.zip" "$api"
