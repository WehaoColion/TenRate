#!/usr/bin/env python3
"""Disposable CI instrumentation only. No app-private writes or fixture database seeding."""
import hashlib, os, pathlib, re, struct, subprocess, sys, time, xml.etree.ElementTree as ET, zlib

PKG = "com.ofairyo.gridtimer"
OLD = "9f568b28e69b95ef3176b2dfef0d97f5127b1069c8fe07b1a5412587089134a3"
PAST, LIVE = "StableV5ArchiveSample", "StableV5LiveSample"
PUBLIC = "/sdcard/Pictures/TenRateStableWitness"
IMAGE = PUBLIC + "/witness.png"

def png(i):
    def chunk(t, b): return struct.pack(">I", len(b)) + t + b + struct.pack(">I", zlib.crc32(t+b))
    rgb = bytes(([198, 39, 42], [28, 82, 174])[i])
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", 32, 32, 8, 2, 0, 0, 0)) + chunk(b"IDAT", zlib.compress((b"\0"+rgb*32)*32)) + chunk(b"IEND", b"")

def create(d):
    d.mkdir(exist_ok=False)
    for i, n in enumerate(("historical", "live")): (d/(n+".png")).write_bytes(png(i))

def adb(*a):
    return subprocess.check_output(["adb", "-s", os.environ["ANDROID_SERIAL"], *map(str,a)], timeout=50).decode("utf-8",errors="strict").replace("\r","").strip()
def sh(*a): return adb("shell",*a)
def guard():
    if os.environ.get("GITHUB_ACTIONS") != "true" or not re.fullmatch(r"emulator-[0-9]+",os.environ.get("ANDROID_SERIAL","")): raise ValueError("dedicated Actions emulator required")
    if sh("getprop","ro.build.version.sdk") not in ("35","36") or (sh("getprop","ro.boot.qemu")!="1" and sh("getprop","ro.kernel.qemu")!="1") or sh("id","-u")!="0": raise ValueError("wrong device or uid")
    s=sh("pm","path",PKG)
    if not re.fullmatch(r"package:/data/app/[A-Za-z0-9_=/~.+-]+/base\.apk",s) or sh("sha256sum",s[8:]).split()[0]!=OLD: raise ValueError("not official v3.0.2.14 APK")
def tree():
    # Unlink only our own UI dump before every read: never accept stale output.
    f="/data/local/tmp/tenrate_stable_witness_ui.xml"
    sh("rm","-f",f)
    out=sh("uiautomator","dump",f)
    if "dumped to:" not in out.lower(): raise ValueError("UI dump failed")
    return list(ET.fromstring(adb("exec-out","cat",f)).iter("node"))
def rect(n):
    m=re.fullmatch(r"\[(-?\d+),(-?\d+)\]\[(-?\d+),(-?\d+)\]",n.get("bounds",""))
    if m:
        a,b,c,d=map(int,m.groups())
        if c>a and d>b: return ((a+c)//2,(b+d)//2)
    return None
def wait_nodes(pred, sec=30):
    until=time.monotonic()+sec
    while time.monotonic()<until:
        ns=[x for x in tree() if rect(x) and pred(x)]
        if ns: return ns
        time.sleep(.6)
    raise RuntimeError("expected UI control unavailable")
def exact(n,*names):
    return n.get("text") in names or n.get("content-desc") in names
def tap(n): sh("input","tap",*rect(n)); time.sleep(.6)
def hit(*names,package=PKG):
    ns=wait_nodes(lambda n: n.get("package")==package and exact(n,*names))
    if len(set(rect(x) for x in ns))!=1: raise ValueError("ambiguous control: "+repr(names))
    tap(ns[0])
def visible(*names):
    return wait_nodes(lambda n:n.get("package")==PKG and exact(n,*names))
def stage(file):
    adb("push",file,IMAGE)
    if sh("sha256sum",IMAGE).split()[0]!=hashlib.sha256(pathlib.Path(file).read_bytes()).hexdigest(): raise ValueError("staged gallery hash mismatch")
    sh("am","broadcast","-a","android.intent.action.MEDIA_SCANNER_SCAN_FILE","-d","file://"+IMAGE)
    time.sleep(2)
def choose():
    hit("图片","Image","Photo","图片库","添加图片")
    def thumbnail(n):
        pkg=n.get("package","")
        return (pkg in ("com.android.providers.media.module","com.google.android.providers.media.module","com.android.providers.media","com.google.android.photopicker","com.android.photopicker")) and n.get("resource-id","").rsplit("/",1)[-1] in ("icon_thumbnail","media_thumbnail","thumbnail")
    pics=wait_nodes(thumbnail)
    if len(pics)!=1: raise ValueError("dedicated picker did not contain exactly one photo")
    provider=pics[0].get("package"); tap(pics[0])
    ns=wait_nodes(lambda n:n.get("package")==provider and (n.get("resource-id","").rsplit("/",1)[-1] in ("button_add","button_done","done_button","add_button") or re.fullmatch(r"(?:Add|Done|添加|完成)(?:\s*[\(（]1[\)）])?", n.get("text",""),re.I)))
    if len(set(rect(x) for x in ns))!=1: raise ValueError("ambiguous picker confirmation")
    tap(ns[0])
def image_note(title):
    hit("新建","New"); fields=wait_nodes(lambda n:n.get("package")==PKG and n.get("class","").endswith("EditText"))
    fields.sort(key=lambda n:rect(n)[1]); tap(fields[0]); sh("input","text",title)
    visible(title); choose(); visible(title)
    hit("完成","Done"); visible("最近便签","Recent notes")
    # Real old release may batch persistence/snapshots. Wait before changing our source.
    time.sleep(6)
def seed(d):
    guard()
    sh("mkdir","-p","/sdcard/Pictures"); sh("mkdir",PUBLIC)
    sh("cmd","locale","set-app-locales",PKG,"--locales","zh-CN")
    sh("am","start","-W","-n",PKG+"/.MainActivity")
    # Allow only the notification permission panel of this empty, disposable emulator.
    for _ in range(15):
        ns=tree()
        if any(n.get("package")==PKG and exact(n,"便签","Sticky notes","Quick notes","最近便签") for n in ns): break
        no=[n for n in ns if "permissioncontroller" in n.get("package","") and exact(n,"不允许","Don't allow","Don’t allow")]
        if len(no)==1: tap(no[0])
        time.sleep(.5)
    if not any(n.get("package")==PKG and exact(n,"最近便签","Recent notes") for n in tree()): hit("便签","Sticky notes","Quick notes")
    visible("最近便签","Recent notes")
    stage(d/"historical.png"); image_note(PAST)
    time.sleep(47)  # allow the old stable snapshot cadence before the next durable change
    stage(d/"live.png"); image_note(LIVE)
    # .14 retention policy can depend on durable revision cadence, not merely UI visibility.
    time.sleep(47)
    hit(PAST); visible(PAST); hit("更多","More"); hit("删除便签","Delete note"); visible("移入回收站","Move to trash"); hit("确认","Confirm")
    visible("最近便签","Recent notes"); hit("回收站","Trash")
    visible(PAST)
    ns=tree()
    # Only the single synthetic trash entry may be purged. Never clear a trash folder.
    buttons=[n for n in ns if n.get("package")==PKG and exact(n,"彻底删除","Delete permanently") and rect(n)]
    if len(buttons)!=1: raise ValueError("must see one synthetic trash row with one delete control")
    tap(buttons[0]); visible("彻底删除","Delete permanently"); hit("确认","Confirm")
    time.sleep(5)
    print("stable_old_ui_fixture_actions=completed (baseline oracle still required)")

if __name__=="__main__":
    cmd, path=sys.argv[1:]; d=pathlib.Path(path)
    if cmd=="generate": create(d)
    elif cmd=="seed": seed(d)
    else: raise SystemExit(2)
