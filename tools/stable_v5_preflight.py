#!/usr/bin/env python3
"""Non-scoring recorder for a fresh Actions emulator containing only synthetic data."""
import collections
import hashlib
import json
import os
from pathlib import Path
import re
import struct
import subprocess
import sys
import xml.etree.ElementTree as ET

import android_stable_v5_ui_fixture as ui
from stable_v5_gallery_index import image_index as gallery_index

def binary_adb(*args):
    return subprocess.check_output(
        ["adb", "-s", os.environ["ANDROID_SERIAL"], *args], timeout=10,
        stderr=subprocess.DEVNULL)

def focus():
    raw=binary_adb("shell", "dumpsys", "window").decode(errors="replace")
    return sorted({m.group(1) for line in raw.splitlines()
                   if re.search(r"mCurrentFocus=|mFocusedApp=",line)
                   for m in re.finditer(r"\b([A-Za-z][\w.]*/[A-Za-z.$][\w.$]*)",line)})

def public_shape(root):
    # Do not copy text, content descriptions, paths, accounts or full hierarchy to Actions.
    counts = collections.Counter()
    safe = re.compile(r"[a-zA-Z0-9_.$:/-]{1,180}")
    for n in root.iter("node"):
        tup = tuple(n.get(k,"") for k in ("package","class","resource-id"))
        counts[tuple(v if safe.fullmatch(v) else "" for v in tup)] += 1
    return [list(k)+[v] for k,v in sorted(counts.items())]

def image_index(expected):
    return gallery_index(expected, binary_adb)

def png_info(data):
    if (len(data)<45 or not data.startswith(b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR") or
        data[-12:] != b"\x00\x00\x00\x00IEND\xaeB\x60\x82"):
        raise ValueError("incomplete screencap PNG")
    w,h=struct.unpack(">II",data[16:24])
    if not (0<w<=8192 and 0<h<=8192): raise ValueError("invalid screen dimensions")
    return {"width":w,"height":h,"bytes":len(data),"sha256":hashlib.sha256(data).hexdigest()}

def record(report,tag,func):
    try: report[tag]=func()
    except (OSError, ValueError, RuntimeError, subprocess.SubprocessError) as e:
        report[tag+"_error"]=type(e).__name__
        return False
    return True

class Observer:
    def __init__(self,d,raw,out):
        self.raw=raw
        self.out=out
        self.good={}
        self.d=d
    def __call__(self,phase,event):
        # All labels/paths are code-owned. Only record while the pinned old APK is installed.
        ui.guard()
        ph={ui.PAST:"historical",ui.LIVE:"live","fixture":"fixture"}[phase]
        assert event in ("thumbnail-found","thumbnail-failure","failure")
        stem=ph+"-"+event
        report={"phase":ph,"event":event,"api":ui.sh("getprop","ro.build.version.sdk"),
                "old_sha256":ui.OLD,"source":os.environ["GITHUB_SHA"],
                "diagnostic_only":True}
        def screen():
            data=binary_adb("exec-out","screencap","-p")
            info=png_info(data); (self.raw/(stem+".png")).write_bytes(data)
            return info
        def hierarchy():
            root=ui.fresh_root()
            # A parsed snapshot of this fresh UI only. Keep text/screen on the scratch runner.
            (self.raw/(stem+".xml")).write_bytes(ET.tostring(root,encoding="utf-8"))
            return {"shape":public_shape(root),
                    "visible_exact_thumbnails":sum(bool(ui.rect(x) and ui.thumbnail(x)) for x in root.iter("node"))}
        g=record(report,"screen",screen)
        g=record(report,"focus",focus) and g
        g=record(report,"hierarchy",hierarchy) and g
        if ph in ("historical","live"):
            expected=hashlib.sha256((self.d/(ph+".png")).read_bytes()).hexdigest()
            report["expected_image_sha256"]=expected
            g=record(report,"index",lambda: image_index(expected)) and g
            index=report.get("index",[])
            self.good[ph]=(g and bool(report.get("focus")) and event=="thumbnail-found" and
                           report["hierarchy"]["visible_exact_thumbnails"]==1 and
                           len(index)==1 and index[0].get("matches_expected") is True and index[0].get("mime")=="image/png")
        (self.out/(stem+".json")).write_text(json.dumps(report,sort_keys=True,indent=2)+"\n")

def main():
    os.umask(0o077)
    d,raw,out=map(Path,sys.argv[1:])
    ui.guard()
    # Hardcoded hash from the signed release; additionally require the fresh dedicated runner's files.
    if any((d/(n+".png")).read_bytes()!=ui.png(i) for i,n in enumerate(("historical","live"))):
        raise ValueError("old-only preflight inputs must be the two exact generated samples")
    observer=Observer(d,raw,out)
    try:
        ui.seed(d,observer)
    except Exception:
        # Best-effort evidence for a failure before the picker, too. Never convert failure to success.
        try: observer("fixture","failure")
        except Exception as ex: print("additional capture unavailable:",type(ex).__name__,file=sys.stderr)
        raise
    if observer.good!={"historical":True,"live":True}:
        raise SystemExit("old UI ran but evidence incomplete; no upgrade ran")
    print("old UI exercise and two index receipts complete; no upgrade ran")

if __name__=="__main__": main()
