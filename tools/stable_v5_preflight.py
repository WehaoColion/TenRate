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

def picker_semantics(root):
    # The API36 picker may have no resource IDs. Record only roles, booleans, and
    # known static screen markers; never export arbitrary photo descriptions.
    profiles=collections.Counter()
    known={"photos":("Photos","照片"),"albums":("Albums","相册"),
           "empty":("No photos","No photos or videos","没有照片","暂无照片"),
           "got_it":("Got it","知道了","了解"),"recent":("Recent","Recently added","最近"),
           "today":("Today","今天"),"search":("Search","搜索"),"selected":("Selected","已选择"),
           "choose":("Choose photos","Select photos","选择照片"),"gallery":("Gallery","图库"),
           "allow":("Allow","允许"),"add":("Add","添加"),"done":("Done","完成")}
    seen=set()
    for n in root.iter("node"):
        if n.get("package") not in {"com.google.android.photopicker","com.android.photopicker"} or not ui.rect(n):continue
        role=n.get("class","").split(".")[-1]
        for k,labels in known.items():
            if ui.exact(n,*labels):seen.add(k)
        profiles[(role if re.fullmatch(r"[A-Za-z0-9_]{1,48}",role) else "",
                  n.get("clickable")=="true",n.get("selected")=="true",
                  n.get("scrollable")=="true",bool(n.get("text")),bool(n.get("content-desc")))]+=1
    return {"markers":sorted(seen),"profiles":[list(k)+[v] for k,v in sorted(profiles.items())]}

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
        self.failure_started=False
    def __call__(self,phase,event):
        # All labels/paths are code-owned. Only record while the pinned old APK is installed.
        specific=event in {"failed-"+label for label in ui.ARCHIVE_STEPS}
        failure=specific or event in ("failure","thumbnail-failure")
        if failure and self.failure_started:return
        if failure:self.failure_started=True
        ui.guard()
        ph={ui.PAST:"historical",ui.LIVE:"live","fixture":"fixture"}[phase]
        assert event in (*ui.witness.FOUND,"diagnostic-only","thumbnail-failure","failure") or (ph=="fixture" and specific)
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
            info={"shape":public_shape(root),
                    "fixture_markers":ui.viewport.marker_ids(root,ui.PKG),
                    "picker_semantics":picker_semantics(root),
                    "visible_exact_thumbnails":sum(bool(ui.rect(x) and ui.thumbnail(x)) for x in root.iter("node"))}
            if failure:
                info["editable_lengths"]=[len(n.get("text","")) for n in root.iter("node")
                    if n.get("package")==ui.PKG and n.get("class","").endswith("EditText")]
            if report["api"]=="36" and ph in ("historical","live"):
                nodes=list(root.iter("node"))
                pkg=ui.witness.package(nodes)
                if pkg and any(f.split("/",1)[0]==pkg for f in report.get("focus",[])):
                    pixel_frame=binary_adb("exec-out","screencap")
                    info["visible_witness_color_tiles"]=len(ui.witness.color_tiles(
                        nodes,pixel_frame,pkg,int(ph=="live")))
                    if failure or event=="diagnostic-only":
                        # Structural evidence only; this is not an acceptance fallback.
                        info["witness_pixel_counts"]=ui.witness.diagnostic_counts(
                            nodes,pixel_frame,pkg,int(ph=="live"))
            return info
        g=record(report,"screen",screen)
        g=record(report,"focus",focus) and g
        g=record(report,"hierarchy",hierarchy) and g
        if ph in ("historical","live"):
            expected=hashlib.sha256((self.d/(ph+".png")).read_bytes()).hexdigest()
            report["expected_image_sha256"]=expected
            g=record(report,"index",lambda: image_index(expected)) and g
            index=report.get("index",[])
            self.good[ph]=(g and bool(report.get("focus")) and ((event=="thumbnail-found" and
                           report["hierarchy"]["visible_exact_thumbnails"]==1) or
                           (event=="color-thumbnail-found" and report["hierarchy"].get("visible_witness_color_tiles")==1)) and
                           len(index)==1 and index[0].get("matches_expected") is True and index[0].get("mime")=="image/png")
        (self.out/(stem+".json")).write_text(json.dumps(report,sort_keys=True,indent=2)+"\n")
        if event=="diagnostic-only":
            if ph not in ("historical","live") or not g or len(index)!=1 or not index[0].get("matches_expected"):
                raise RuntimeError("incomplete synthetic input evidence")
            print("old_v5_observed_fixture="+ph+" "+json.dumps(report["hierarchy"]["witness_pixel_counts"],sort_keys=True),flush=True)
        if failure:print("old_v5_first_failure_receipt="+json.dumps(report,sort_keys=True,separators=(",",":")),flush=True)

def main():
    os.umask(0o077)
    scored=sys.argv[1]=="--scored-seed"
    if scored:
        d=Path(sys.argv[2])
        raw=d.parent/"old-only-failure-raw";out=d.parent/"old-only-failure-receipts"
        raw.mkdir(mode=0o700);out.mkdir(mode=0o700)
    else:
        d,raw,out=map(Path,sys.argv[1:])
    ui.guard()
    # Hardcoded hash from the signed release; additionally require the fresh dedicated runner's files.
    if any((d/(n+".png")).read_bytes()!=ui.png(i) for i,n in enumerate(("historical","live"))):
        raise ValueError("old-only preflight inputs must be the two exact generated samples")
    observer=Observer(d,raw,out)
    if not scored and os.environ.get("SAMPLE_ONLY"):
        ui.seed(d,observer,os.environ["SAMPLE_ONLY"])
        print("Unscored: observed one synthetic photo on the old app. No selection or upgrade.")
        return
    try:
        # In the scored run observe only a failure, never insert capture latency in
        # the actions or evidence for a passing seed.
        ui.seed(d,(lambda phase,event: None if event in ui.witness.FOUND else observer(phase,event)) if scored else observer)
    except Exception:
        # Best-effort evidence for a failure before the picker, too. Never convert failure to success.
        try: observer("fixture","failure")
        except Exception as ex: print("additional capture unavailable:",type(ex).__name__,file=sys.stderr)
        raise
    if scored:return
    if observer.good!={"historical":True,"live":True}:
        raise SystemExit("old UI ran but evidence incomplete; no upgrade ran")
    print("old UI exercise and two index receipts complete; no upgrade ran")

if __name__=="__main__": main()
