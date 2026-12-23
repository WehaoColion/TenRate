#!/usr/bin/env bash
# Disposable emulator only. Never upload copied databases, user media, UI dumps or private state.
set -euo pipefail
umask 077
[[ ${GITHUB_ACTIONS:-} == true && ($1 == 35 || $1 == 36) ]]
list=$(adb devices | awk 'NR>1 && NF{print $1,$2}'); [[ $list =~ ^(emulator-[0-9]+)\ device$ ]]
export ANDROID_SERIAL=${BASH_REMATCH[1]}
test "$(adb -s "$ANDROID_SERIAL" shell getprop ro.build.version.sdk | tr -d '\r')" = "$1"
adb -s "$ANDROID_SERIAL" root; timeout 60 adb -s "$ANDROID_SERIAL" wait-for-device
test "$(adb -s "$ANDROID_SERIAL" shell id -u | tr -d '\r')" = 0
python3 tools/test_stable_v5_open_ready.py
for step in install-old seed baseline upgrade open-check open-check; do
  if [[ $step == seed ]]; then
    timeout -k 10 600 python3 tools/android_stable_v5_ui_fixture.py seed "$ART/png" | tee -a "$ART/witness.log"
  else
    timeout -k 10 900 bash tools/android_stable_v5_signed_upgrade.sh "$step" | tee -a "$ART/witness.log"
  fi
done

# Each cold-launch evidence record must correspond to this signed candidate.
test "$(grep -Fxc "stable_v5_note_home=verified candidate_sha=$NEW_SHA same_process=true" "$ART/witness.log")" -eq 2
