"""Final CI report guard; the Rust oracle performs the actual independent byte checks."""
import re
import sys
from pathlib import Path


def validate(lines, api, apk, live, history):
    if (api not in ("35", "36") or live == history
            or not all(re.fullmatch("[0-9a-f]{64}", x) for x in (apk, live, history))):
        raise ValueError("invalid expected API, APK digest or fixture identities")

    # Consume only machine receipts, not diagnostic text. Missing, duplicate,
    # out-of-order or stray receipts must not turn into a successful report.
    prefixes = ("stable_v5_step_completed=", "stable_v5_note_home=", "stable_v5_data_checkpoint=")
    rows = [line.rstrip("\r\n") for line in lines if line.startswith(prefixes)]
    if len(rows) != 12:
        raise ValueError("incomplete or ambiguous upgrade lifecycle")
    first = re.fullmatch(r"stable_v5_data_checkpoint=before source_schema=7 successor_schema=7 "
                         r"history_rows=([1-9][0-9]*) exact_current=true exact_history=true "
                         r"live_media_sha=([0-9a-f]{64}) exclusive_media_sha=([0-9a-f]{64})", rows[1])
    if not first or first.group(2, 3) != (live, history):
        raise ValueError("missing independent old v7 baseline or media identity mismatch")
    count = first.group(1)

    def step(name):
        return f"stable_v5_step_completed={name} api={api} candidate_sha={apk}"

    def data(phase, schema):
        return (f"stable_v5_data_checkpoint={phase} source_schema=7 successor_schema={schema} "
                f"history_rows={count} exact_current=true exact_history=true "
                f"live_media_sha={live} exclusive_media_sha={history}")

    cold = [f"stable_v5_note_home=verified candidate_sha={apk} same_process=true",
            data("opened", 11), step("open-check")]
    expected = [step("install-old"), data("before", 7), step("baseline"), data("before", 7),
                data("installed", 7), step("upgrade"), *cold, *cold]
    if rows != expected:
        raise ValueError("upgrade receipts do not match the ordered, signed, two-cold-open data contract")
    return f"Verified Android API {api} signed candidate {apk}: {count} history rows and two media generations after both cold opens."


if __name__ == "__main__":
    if len(sys.argv) != 6:
        sys.exit("usage: android_upgrade_receipt.py LOG API APK_SHA LIVE_SHA HISTORY_SHA")
    with Path(sys.argv[1]).open(encoding="utf-8") as f:
        print(validate(f, *sys.argv[2:]))
