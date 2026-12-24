#!/usr/bin/env bash
# Run only inside a fresh CI AVD seeded offline by the real .93 UI.
# Each call emits only an identity/byte-comparison receipt, never a UI-stage PASS.
# Required: OLD_APK, NEW_APK, NEW_SHA, NEW_VERSION, MEDIA_SHA, V11_COMPARE,
# ANDROID_SERIAL, BASELINE_DIR (caller-owned private absolute path, initially absent).
# Commands: baseline, upgrade, check. Operator supplies genuine per-phase UI evidence separately.
set -euo pipefail
umask 077
: "${OLD_APK:?}" "${NEW_APK:?}" "${NEW_SHA:?}" "${NEW_VERSION:?}" "${MEDIA_SHA:?}" "${V11_COMPARE:?}" "${ANDROID_SERIAL:?}" "${BASELINE_DIR:?}"
[[ ${GITHUB_ACTIONS:-} == true && $ANDROID_SERIAL =~ ^emulator-[0-9]+$ && $NEW_SHA =~ ^[a-f0-9]{64}$ && $MEDIA_SHA =~ ^[a-f0-9]{64}$ && $BASELINE_DIR == /* && $BASELINE_DIR != / ]]
[[ $NEW_VERSION =~ ^[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+$ && $NEW_VERSION != 3.0.3.93 ]]
pkg=com.ofairyo.gridtimer
old_sha=fc133db48f1cad938992a1fd5c29f3f2384a6400c33a3ac813b016e703b28177
cert=4ac7b86a600bbb3215a6187018c1442efcf3ffb25cdbeea0082cab81ef4d605f
[[ $NEW_SHA != "$old_sha" ]]
ad(){ timeout -k 5 180 adb -s "$ANDROID_SERIAL" "$@"; }
shd(){ ad shell "$@" | tr -d '\r'; }
sha(){ sha256sum < "$1" | cut -d' ' -f1; }
[[ $(shd getprop ro.kernel.qemu) == 1 || $(shd getprop ro.boot.qemu) == 1 ]]
api=$(shd getprop ro.build.version.sdk)
[[ $api == 35 || $api == 36 ]]
[[ $(shd id -u) == 0 ]]
[[ $(sha "$OLD_APK") == "$old_sha" && $(sha "$NEW_APK") == "$NEW_SHA" ]]
identity(){
  local a=$1 version=$2 badging sig
  badging=$(aapt dump badging "$a" | sed -n '1p') || return 1
  [[ $badging == "package: name='$pkg' "* && $badging == *" versionName='$version'"* ]] || return 1
  sig=$(apksigner verify --verbose --print-certs "$a") || return 1
  [[ $(printf '%s\n' "$sig" | sed -nE 's/^Signer #[0-9]+ certificate SHA-256 digest: //p') == "$cert" ]] || return 1
  sed -n "s/.* versionCode='\([0-9][0-9]*\)'.*/\1/p" <<< "$badging"
}
old_code=$(identity "$OLD_APK" 3.0.3.93) || exit 1
new_code=$(identity "$NEW_APK" "$NEW_VERSION") || exit 1
[[ $old_code == 30226 && $new_code =~ ^[0-9]+$ ]] && (( 10#$new_code > 30226 )) || exit 1
installed(){
  local path; path=$(shd pm path "$pkg")
  [[ $path =~ ^package:(/data/app/[a-zA-Z0-9_=/~.+-]+/base\.apk)$ ]] || return 1
  shd sha256sum "${BASH_REMATCH[1]}" | cut -d' ' -f1
}
device_identity(){
  local uid first fingerprint boot
  uid=$(shd cmd package list packages -U "$pkg" | sed -n "s/^package:com\.ofairyo\.gridtimer uid:\([0-9][0-9]*\)$/\1/p")
  first=$(shd dumpsys package "$pkg" | sed -n 's/^[[:space:]]*firstInstallTime=//p' | sort -u)
  fingerprint=$(shd getprop ro.build.fingerprint)
  boot=$(shd cat /proc/sys/kernel/random/boot_id)
  [[ $uid =~ ^[0-9]+$ && $first =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}\ [0-9:]+$ && -n $fingerprint && $boot =~ ^[a-f0-9-]{36}$ ]] || return 1
  printf '%s\n' "$ANDROID_SERIAL" "$api" "$fingerprint" "$boot" "$uid" "$first" "$NEW_SHA" "$MEDIA_SHA"
}
stopped(){
  local names; names=$(shd ps -A -o NAME)
  [[ -n $names ]] && ! grep -Eq '^com\.ofairyo\.gridtimer(:.*)?$' <<< "$names"
}
copy_stopped(){
  local dir=$1
  mkdir -m700 "$dir"
  stopped
  ad pull "/data/user/0/$pkg/databases" "$dir/databases" >/dev/null
  mkdir -p "$dir/files/note_media"
  ad pull "/data/user/0/$pkg/files/note_media/guest" "$dir/files/note_media/guest" >/dev/null
  stopped
  [[ -f $dir/databases/app_state.db && -z $(find "$dir" ! -type f ! -type d -print -quit) ]]
}
manifest(){ (cd "$1"; find . -type f -print0 | LC_ALL=C sort -z | xargs -0 -r sha256sum --); }
compare(){
  timeout -k 10 900 "$V11_COMPARE" --compare-frozen-v11 "$1/databases/app_state.db" "$2/databases/app_state.db" "$MEDIA_SHA"
}
tmp=$(mktemp -d); trap 'rm -rf -- "$tmp"' EXIT
case "${1:-}" in
baseline)
  [[ ! -e $BASELINE_DIR && $(installed) == "$old_sha" ]]
  mkdir -m700 "$BASELINE_DIR"
  device_identity > "$BASELINE_DIR/identity"
  ad shell am force-stop "$pkg"
  copy_stopped "$BASELINE_DIR/frozen"
  manifest "$BASELINE_DIR/frozen" > "$BASELINE_DIR/manifest"
  cp -a "$BASELINE_DIR/frozen" "$tmp/base"
  copy_stopped "$tmp/independent"; compare "$tmp/base" "$tmp/independent"
  touch "$BASELINE_DIR/verified"
  ;;
upgrade|check)
  [[ -f $BASELINE_DIR/verified ]]
  device_identity > "$tmp/identity"; cmp "$BASELINE_DIR/identity" "$tmp/identity"
  manifest "$BASELINE_DIR/frozen" > "$tmp/manifest"; cmp "$BASELINE_DIR/manifest" "$tmp/manifest"
  if [[ $1 == upgrade ]]; then
    [[ $(installed) == "$old_sha" ]]
    ad shell am force-stop "$pkg"; stopped
    cp -a "$BASELINE_DIR/frozen" "$tmp/prebase"; copy_stopped "$tmp/pre"; compare "$tmp/prebase" "$tmp/pre"
    ad install -r "$NEW_APK"
  fi
  [[ $(installed) == "$NEW_SHA" ]]
  device_identity > "$tmp/identity"; cmp "$BASELINE_DIR/identity" "$tmp/identity"
  ad shell am force-stop "$pkg"; copy_stopped "$tmp/current"
  cp -a "$BASELINE_DIR/frozen" "$tmp/base"; compare "$tmp/base" "$tmp/current"
  ;;
*) exit 2 ;;
esac
printf 'v11_snapshot_comparison=passed command=%s api=%s candidate_sha=%s\n' "$1" "$api" "$NEW_SHA"
