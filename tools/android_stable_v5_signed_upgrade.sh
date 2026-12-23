#!/usr/bin/env bash
# Official stable v3.0.2.14 vs original-signed candidate. Run only on an empty CI AVD.
# install-old -> seed a disposable guest through old UI -> baseline -> upgrade -> open-check -> check
# LIVE_SHA/HISTORY_SHA must be derived independently from two fixture files before import.
# Set CANDIDATE_COMPARE to the host binary built with --features device-readback (no writes to source DB).
# Baseline will FAIL unless the live file is in a current note, and the other file is only in old history.
# check after tested interruption / space retry is a data checkpoint only; record actual actions independently.
set -euo pipefail
umask 077
: "${OLD_APK:?}" "${NEW_APK:?}" "${NEW_SHA:?}" "${NEW_VERSION:?}" "${HISTORY_SHA:?}" "${LIVE_SHA:?}" "${CANDIDATE_COMPARE:?}" "${ANDROID_SERIAL:?}" "${BASELINE_DIR:?}"
[[ ${GITHUB_ACTIONS:-} == true && $ANDROID_SERIAL =~ ^emulator-[0-9]+$ && $NEW_SHA =~ ^[a-f0-9]{64}$ && $HISTORY_SHA =~ ^[a-f0-9]{64}$ && $LIVE_SHA =~ ^[a-f0-9]{64}$ && $LIVE_SHA != "$HISTORY_SHA" && $BASELINE_DIR == /* && $BASELINE_DIR != / ]]
[[ $NEW_VERSION =~ ^[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+$ && $NEW_VERSION != 3.0.2.14 ]]
pkg=com.ofairyo.gridtimer
old_sha=9f568b28e69b95ef3176b2dfef0d97f5127b1069c8fe07b1a5412587089134a3
cert=4ac7b86a600bbb3215a6187018c1442efcf3ffb25cdbeea0082cab81ef4d605f
[[ $NEW_SHA != "$old_sha" && $(stat -c %s "$OLD_APK") == 25682453 ]]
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
old_code=$(identity "$OLD_APK" 3.0.2.14) || exit 1
new_code=$(identity "$NEW_APK" "$NEW_VERSION") || exit 1
[[ $old_code == 30016 && $new_code =~ ^[0-9]+$ ]] && (( 10#$new_code > 30016 )) || exit 1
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
  printf '%s\n' "$ANDROID_SERIAL" "$api" "$fingerprint" "$boot" "$uid" "$first" "$NEW_SHA" "$LIVE_SHA" "$HISTORY_SHA"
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
  timeout -k 10 900 "$CANDIDATE_COMPARE" --compare-official-stable-v5 "$1/databases/app_state.db" "$2/databases/app_state.db" "$LIVE_SHA" "$HISTORY_SHA" "$3"
}
tmp=$(mktemp -d); trap 'rm -rf -- "$tmp"' EXIT
case "${1:-}" in
install-old)
  [[ ! -e $BASELINE_DIR && -z $(shd cmd package list packages "$pkg") ]]
  ad install "$OLD_APK"
  [[ $(installed) == "$old_sha" ]]
  ;;
baseline)
  [[ ! -e $BASELINE_DIR && $(installed) == "$old_sha" ]]
  mkdir -m700 "$BASELINE_DIR"
  device_identity > "$BASELINE_DIR/identity"
  ad shell am force-stop "$pkg"
  copy_stopped "$BASELINE_DIR/frozen"
  manifest "$BASELINE_DIR/frozen" > "$BASELINE_DIR/manifest"
  cp -a "$BASELINE_DIR/frozen" "$tmp/base"
  copy_stopped "$tmp/independent"; compare "$tmp/base" "$tmp/independent" before
  touch "$BASELINE_DIR/verified"
  ;;
upgrade|open-check|check)
  [[ -f $BASELINE_DIR/verified ]]
  device_identity > "$tmp/identity"; cmp "$BASELINE_DIR/identity" "$tmp/identity"
  manifest "$BASELINE_DIR/frozen" > "$tmp/manifest"; cmp "$BASELINE_DIR/manifest" "$tmp/manifest"
  if [[ $1 == upgrade ]]; then
    [[ $(installed) == "$old_sha" ]]
    ad shell am force-stop "$pkg"; stopped
    cp -a "$BASELINE_DIR/frozen" "$tmp/prebase"; copy_stopped "$tmp/pre"; compare "$tmp/prebase" "$tmp/pre" before
    ad install -r "$NEW_APK"
  fi
  [[ $(installed) == "$NEW_SHA" ]]
  device_identity > "$tmp/identity"; cmp "$BASELINE_DIR/identity" "$tmp/identity"
  phase=opened
  if [[ $1 == upgrade ]]; then
    phase=installed
  elif [[ $1 == open-check ]]; then
    stopped  # This must be a cold launch, not a surviving activity.
    component=$(shd cmd package resolve-activity --brief -a android.intent.action.MAIN -c android.intent.category.LAUNCHER "$pkg" | tail -n1)
    [[ $component == "$pkg/"* && $component =~ ^[A-Za-z0-9_./$]+$ ]]
    output=$(shd am start -W -n "$component")
    grep -Fxq 'Status: ok' <<< "$output"
    # Activity launch alone is insufficient: require live app foreground and DB schema after app migration.
    ready=0
    for n in {1..60}; do
      window=$(shd dumpsys activity activities)
      resumed=$(grep -E 'mResumedActivity|topResumedActivity' <<< "$window" || true)
      if grep -Fq "$pkg/" <<< "$resumed"; then ready=1; break; fi
      sleep 1
    done
    (( ready==1 ))
    # The shell is resumed before the repository restores old data. Observe the live
    # old note in the real candidate UI before force-stop; never edit or seed it.
    timeout -k 5 150 python3 tools/stable_v5_open_ready.py
  fi
  ad shell am force-stop "$pkg"; copy_stopped "$tmp/current"
  cp -a "$BASELINE_DIR/frozen" "$tmp/base"; compare "$tmp/base" "$tmp/current" "$phase"
  ;;
*) exit 2 ;;
esac
printf 'stable_v5_step_completed=%s api=%s candidate_sha=%s\n' "$1" "$api" "$NEW_SHA"
