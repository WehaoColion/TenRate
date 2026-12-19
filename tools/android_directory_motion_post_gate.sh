#!/usr/bin/env bash
# Run as one command from the dual-API emulator action on a diagnostic branch.
# The normal probe owns the exit code. The diagnostic runs in an isolated subshell.
gate_dir=knowledge_motion_evidence
opt_in="${TENRATE_DIRECTORY_DIAGNOSTIC:-0}"
expected_api="${TENRATE_DIRECTORY_EXPECTED_API:-}"
serial="${ANDROID_SERIAL:-emulator-5554}"
boot_before=
if [[ $opt_in == 1 ]]; then
  boot_before=$(timeout --kill-after=2s 8s adb -s "$serial" shell cat /proc/sys/kernel/random/boot_id 2>/dev/null) || boot_before=
fi

gate_rc=0
./knowledge_motion_probe "$gate_dir" || gate_rc=$?
readonly gate_rc
# Leave ample room inside the job timeout to report the original verdict.
if [[ $opt_in == 1 && $SECONDS -lt 2700 ]]; then
  (
    out=knowledge_directory_unscored
    diag="${RUNNER_TEMP:?}/directory-buffer-experiment"
    [[ ! -e $out && -n $boot_before ]] || exit 2
    [[ $expected_api == 35 || $expected_api == 36 ]] || exit 2
    boot_after=$(timeout --kill-after=2s 8s adb -s "$serial" shell cat /proc/sys/kernel/random/boot_id) || exit 2
    [[ $boot_before == "$boot_after" ]] || exit 2
    shopt -s nullglob
    receipts=(motion_apk/tenfold_v*.apk.sha256)
    [[ ${#receipts[@]} == 1 ]] || exit 2
    read -r signed_sha _ < "${receipts[0]}" || exit 2
    printf '%s %s %s %s %s %s %s %s\n' \
      "$GITHUB_RUN_ID" "$GITHUB_RUN_ATTEMPT" "$GITHUB_SHA" "$serial" "$boot_after" "$signed_sha" "$gate_rc" "$expected_api" \
      > "$gate_dir/post-gate.exit" || exit 2
    TENRATE_DIAGNOSTIC_SOURCE="$GITHUB_SHA" timeout --kill-after=5s 75s rustc --edition=2021 -D warnings -O \
      tools/android_directory_buffer_experiment.rs -o "$diag" || exit 2
    cleanup() {
      timeout --kill-after=5s 90s "$diag" cleanup "$serial" -- "$out" ||
        printf 'Unscored diagnostic: native display cleanup could not be verified\n' >&2
    }
    trap cleanup EXIT
    trap 'exit 130' INT
    trap 'exit 143' TERM
    timeout --kill-after=5s 240s "$diag" sample "$serial" "$gate_dir" "$out" || exit $?
    # Report only complete numeric trial metrics; reporting cannot change either verdict.
    LC_ALL=C awk -F, -v api="$expected_api" -v rc="$gate_rc" '
      NR == 1 { next }
      NF == 8 && $1 ~ /^[1-4]$/ && $1 == NR-1 &&
      $2 == ((NR == 2 || NR == 5) ? "native" : "low") &&
      $6 ~ /^[0-9]+$/ && $7 ~ /^[0-9]+$/ && $8 ~ /^[0-9]+$/ {
        row[NR] = sprintf("unscored API%s trial%d %s: P90=%dms, janky=%d/%d; scored exit=%d", api, $1, $2, $8, $7, $6, rc); n++
      }
      END { if (NR == 5 && n == 4) for (i=2; i<=5; i++) print row[i] }
    ' "$out/unscored-comparison.csv" 2>/dev/null || :
  ) || printf 'Unscored directory diagnostic incomplete. Original gate exit=%s.\n' "$gate_rc" >&2
fi
exit "$gate_rc"
