#!/usr/bin/env bash
# Run separately on two brand-new throwaway Google APIs emulators, never on a personal device.
set -euo pipefail
[[ $# == 3 ]] || { echo "usage: ANDROID_SERIAL=emulator-PORT $0 GIT_CHECKOUT SIGNED_ARTIFACT_ZIP EXPECTED_API" >&2; exit 2; }
repo=$(realpath "$1"); zip=$(realpath "$2"); api=$3
sha=1f3d02e0a63186b392fdd1dba50c4f2b68cf659c
archive=4abac1aedc728d4b0c46cc2faa7c1b2ddc01c061f8e51c8eb2c6476aa94810dc
certificate=4ac7b86a600bbb3215a6187018c1442efcf3ffb25cdbeea0082cab81ef4d605f
[[ "$api" == 35 || "$api" == 36 ]]
[[ "${ANDROID_SERIAL:-}" =~ ^emulator-[0-9]+$ ]]
[[ "$(adb shell getprop ro.kernel.qemu | tr -d '\r')" == 1 ]]
[[ "$(adb shell getprop ro.build.version.sdk | tr -d '\r')" == "$api" ]]
# No pm clear or uninstall; insist the fixture is a new install on a disposable emulator.
installed=$(adb shell pm list packages com.ofairyo.gridtimer | tr -d '\r')
[[ -z "$installed" ]] || { echo "Use a fresh emulator; existing data will not be touched." >&2; exit 2; }
[[ "$(git -C "$repo" rev-parse "$sha^{commit}")" == "$sha" ]]
[[ "$(sha256sum "$zip" | cut -d ' ' -f 1)" == "$archive" ]]
here=$(cd -- "$(dirname -- "$0")" && pwd)
work=$(mktemp -d); echo "Evidence and temporary build: $work"
mkdir "$work/src" "$work/signed" "$work/evidence"
git -C "$repo" archive "$sha" | tar -x -C "$work/src"
# TMPDIR may be nested inside the checkout. Otherwise git apply can skip the
# target as outside its prefix, return zero and compile the generic stress probe.
git init -q "$work/src"
(cd "$work/src"
 git apply --check "$here/TenRate-3.0.3.118-sticky-ordered-input.patch"
 git apply "$here/TenRate-3.0.3.118-sticky-ordered-input.patch"
 echo '9949f6134e904a392df8fa11b68b7185d43360c4312ac2e9c76cdc69d87782a9  tools/android_knowledge_save_probe.rs' | sha256sum -c -
 rustc --edition=2021 -D warnings -O tools/android_knowledge_save_probe.rs -o "$work/probe")
(cd "$work/signed"; unzip -q "$zip"; tr -d '\r' < tenfold_v3.0.3.118.apk.sha256 | sha256sum -c -)
apk="$work/signed/tenfold_v3.0.3.118.apk"
"${APKSIGNER:-apksigner}" verify --verbose --print-certs "$apk" > "$work/evidence/apksigner.txt"
grep -Fx "Signer #1 certificate SHA-256 digest: $certificate" "$work/evidence/apksigner.txt"
grep -Fx "Number of signers: 1" "$work/evidence/apksigner.txt"
TENRATE_118_APK_SHA256=$(sha256sum "$apk" | cut -d ' ' -f 1); export TENRATE_118_APK_SHA256
printf 'build_run=50207322687\nartifact=17188801185\ncommit=%s\narchive_sha256=%s\napk_sha256=%s\ncert_sha256=%s\napi=%s\nserial=%s\n' "$sha" "$archive" "$TENRATE_118_APK_SHA256" "$certificate" "$api" "$ANDROID_SERIAL" > "$work/evidence/identity.txt"
adb install "$apk"; adb shell cmd locale set-app-locales com.ofairyo.gridtimer --locales zh-CN
"$work/probe" "$work/evidence" --sticky-ordered-input 2>&1 | tee "$work/evidence/console.log"
grep -Ex 'TARGET_PASS: [1-9][0-9]* verified ordered callbacks; 249 exact bytes across all versions after force-stop/restart' "$work/evidence/report.md"
