#!/usr/bin/env bash
# Disposable old-only fixture investigation. No upgraded APK, app-private copies or publisher.
set -euo pipefail
umask 077
[[ ${GITHUB_ACTIONS:-} == true && ($1 == 35 || $1 == 36) ]]
: "${RUNNER_TEMP:?}" "${OLD_APK:?}"
bt="$ANDROID_HOME/build-tools/36.0.0"
sha=9f568b28e69b95ef3176b2dfef0d97f5127b1069c8fe07b1a5412587089134a3
cert=4ac7b86a600bbb3215a6187018c1442efcf3ffb25cdbeea0082cab81ef4d605f
pkg=com.ofairyo.gridtimer
[[ $(wc -c < "$OLD_APK") -eq 25682453 && $(sha256sum < "$OLD_APK" | cut -d' ' -f1) == "$sha" ]]
sig=$("$bt/apksigner" verify --verbose --print-certs "$OLD_APK")
[[ $(sed -nE 's/^Signer #[0-9]+ certificate SHA-256 digest: //p' <<< "$sig") == "$cert" ]]
badging=$("$bt/aapt" dump badging "$OLD_APK")
[[ ${badging%%$'\n'*} == "package: name='$pkg' versionCode='30016' versionName='3.0.2.14'"* ]]
list=$(adb devices | awk 'NR>1 && NF{print $1,$2}')
[[ $list =~ ^(emulator-[0-9]+)\ device$ ]]; export ANDROID_SERIAL=${BASH_REMATCH[1]}
ad(){ timeout -k 5 45 adb -s "$ANDROID_SERIAL" "$@"; }
q(){ ad shell "$@" | tr -d '\r'; }
[[ $(q getprop ro.build.version.sdk) == "$1" ]]
[[ $(q getprop ro.boot.qemu) == 1 || $(q getprop ro.kernel.qemu) == 1 ]]
ad root; ad wait-for-device
[[ $(q id -u) == 0 ]]
before=$(q cmd package list packages "$pkg")
[[ -z $before ]]
# Never install -r, and never clear an existing app, gallery, or emulator for this probe.
check=$(q ls -d /sdcard/Pictures/TenRateStableWitness 2>&1) && {
  echo 'Fixture media directory exists. Refusing to use this device.' >&2; exit 1;
}
[[ $check == *'No such file or directory'* ]]
ad install "$OLD_APK"
private="$RUNNER_TEMP/old-ui-raw"; out="$RUNNER_TEMP/old-ui-receipts"
mkdir -m 700 "$private" "$out"
python3 tools/android_stable_v5_ui_fixture.py generate "$private/png"
timeout -k 10 750 python3 tools/stable_v5_preflight.py "$private/png" "$private" "$out"
