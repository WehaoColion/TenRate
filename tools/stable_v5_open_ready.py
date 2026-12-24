#!/usr/bin/env python3
"""Non-writing upgrade UI witness: select only Notes in the candidate's real dock."""
import os
import re
import time
import android_stable_v5_ui_fixture as ui

DOCK = (("计时", "Timer"), ("便签", "Quick notes", "Sticky notes"),
        ("知识", "Knowledge"), ("风控", "Risk Control"), ("我的", "Me"))
RECENT = ("最近便签", "Recent notes")
MAX_SECONDS = 60


def bounds(n):
    m = re.fullmatch(r"\[(\d+),(\d+)\]\[(\d+),(\d+)\]", n.get("bounds", ""))
    if m:
        l, t, r, b = map(int, m.groups())
        if l < r and t < b:
            return l, t, r, b


def enabled(n):
    return (n.get("package") == ui.PKG and n.get("enabled") == "true"
            and n.get("visible-to-user", "true") != "false" and bounds(n))


def snapshot(root):
    active = root.find("node")
    nodes = list(root.iter("node"))
    if active is None or active.get("package") != ui.PKG or not any(enabled(n) for n in nodes):
        return False, None
    def has(*labels):
        return any(enabled(n) and ui.exact(n, *labels) for n in nodes)
    # Only the live fixture note inside the active Notes home, not an editor or trash view.
    if has(*RECENT) and has("新建", "New") and has(ui.LIVE):
        return True, None
    parents = {c: p for p in root.iter() for c in p}
    where = []
    for labels in DOCK:
        candidates = set()
        for n in nodes:
            if not enabled(n) or not ui.exact(n, *labels):
                continue
            labelled = bounds(n)
            while n.tag == "node" and enabled(n):
                if n.get("clickable") == "true":
                    box = bounds(n)
                    if (box[0] <= labelled[0] and box[1] <= labelled[1] and
                        box[2] >= labelled[2] and box[3] >= labelled[3]):
                        candidates.add(box)
                    break
                n = parents[n]
        # Ambiguous, incomplete, or inert controls are not safe places to tap.
        if len(candidates) != 1:
            return False, None
        where.append(candidates.pop())
    if (any(a[2] > b[0] for a,b in zip(where, where[1:])) or
        max(p[1] for p in where) >= min(p[3] for p in where)):
        return False, None
    l,t,r,b = where[1]
    return False, ((l+r)//2, (t+b)//2)


def drive(frame, tap, clock=time.monotonic, pause=time.sleep):
    until = clock() + MAX_SECONDS
    previous = None
    tapped = False
    while clock() < until:
        ready, pos = snapshot(frame(until))
        if clock() >= until:
            break
        if ready:
            return
        # Two distinct fresh dumps must agree before the only permitted UI action.
        if not tapped and pos and pos == previous:
            tap(*pos)
            tapped = True
        previous = pos
        pause(min(.35, max(0, until-clock())))
    raise RuntimeError("candidate did not display the live witness in Recent notes before deadline")


def main():
    serial = os.environ.get("ANDROID_SERIAL", "")
    expected = os.environ.get("NEW_SHA", "")
    if (os.environ.get("GITHUB_ACTIONS") != "true" or not re.fullmatch(r"emulator-[0-9]+",serial)
            or not re.fullmatch(r"[a-f0-9]{64}", expected) or expected == ui.OLD):
        raise ValueError("dedicated candidate emulator required")
    if (ui.sh("id","-u") != "0" or ui.sh("getprop","ro.build.version.sdk") not in ("35", "36")
            or "1" not in (ui.sh("getprop","ro.kernel.qemu"), ui.sh("getprop","ro.boot.qemu"))):
        raise ValueError("wrong emulator")
    path = ui.sh("pm","path",ui.PKG)
    if (not re.fullmatch(r"package:/data/app/[A-Za-z0-9_=/~.+-]+/base\.apk", path)
            or ui.sh("sha256sum", path[8:]).split()[0] != expected):
        raise ValueError("installed candidate SHA mismatch")
    pid = ui.sh("pidof", ui.PKG)
    if not re.fullmatch(r"[1-9][0-9]*", pid):
        raise RuntimeError("candidate must already be running")
    drive(ui.fresh_root, lambda x,y: ui.sh("input","tap",x,y))
    if ui.sh("pidof",ui.PKG) != pid:
        raise RuntimeError("candidate process changed during cold-open check")
    print("stable_v5_note_home=verified candidate_sha="+expected+" same_process=true")


if __name__ == "__main__":
    main()
