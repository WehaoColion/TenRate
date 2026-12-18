#!/usr/bin/env bash
set -euo pipefail

api=${1:-}
case "$api" in
  35|36) ;;
  *) printf 'Expected Android API 35 or 36\n' >&2; exit 2 ;;
esac
sdk_root=${ANDROID_HOME:?ANDROID_HOME must point to the CI SDK}
package="system-images;android-${api};google_apis;x86_64"
image="$sdk_root/system-images/android-$api/google_apis/x86_64"

image_ready() {
  [[ -s "$image/system.img" && -s "$image/package.xml" ]] &&
    grep -Fq "path=\"$package\"" "$image/package.xml"
}

if image_ready; then
  exit 0
fi
# This step precedes android-emulator-runner, which sets its own PATH.
if ! sdkmanager=$(type -P sdkmanager); then
  sdkmanager="$sdk_root/cmdline-tools/latest/bin/sdkmanager"
fi
if [[ ! -f "$sdkmanager" || ! -x "$sdkmanager" ]]; then
  printf 'No executable sdkmanager in PATH or %s/cmdline-tools/latest/bin; prepare the Android SDK first\n' "$sdk_root" >&2
  exit 127
fi

for attempt in 1 2 3; do
  printf 'Preparing %s (attempt %s/3)\n' "$package" "$attempt"
  if timeout --kill-after=15s 300s "$sdkmanager" --sdk_root="$sdk_root" --install "$package" &&
    image_ready; then
    exit 0
  fi
  if [[ "$attempt" != 3 ]]; then
    sleep "$((attempt * 5))"
  fi
done
printf 'SDK image %s is missing or invalid; storage test did not start\n' "$package" >&2
exit 1
