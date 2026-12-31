#!/usr/bin/env python3
"""Disposable CI instrumentation only. No app-private writes or fixture database seeding."""
import hashlib, os, pathlib, re, struct, subprocess, sys, time, uuid, xml.etree.ElementTree as ET, zlib

from stable_v5_gallery_index import image_index
import stable_v5_fixture_viewport as viewport
import stable_v5_picker_witness as witness

PKG = "com.ofairyo.gridtimer"
OLD = "9f568b28e69b95ef3176b2dfef0d97f5127b1069c8fe07b1a5412587089134a3"
PAST, LIVE = "StableV5ArchiveSample", "StableV5LiveSample"
PUBLIC = "/sdcard/Pictures/TenRateStableWitness"
IMAGE = PUBLIC + "/witness.png"

def png(i):
    def chunk(t, b): return struct.pack(">I", len(b)) + t + b + struct.pack(">I", zlib.crc32(t+b))
    rgb = bytes(witness.RGB[i])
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
class FreshUIUnavailable(RuntimeError):
    """Only bounded transient hierarchy failures; never wrong ACK, transport or root."""

class TransientDump(Exception):
    pass

def _remaining(until):
    left = until - time.monotonic()
    if left <= 0:
        raise TransientDump("deadline")
    return left

def _ui_cmd(until, *args):
    return subprocess.run(["adb", "-s", os.environ["ANDROID_SERIAL"], *args],
                          capture_output=True, timeout=min(8, _remaining(until)))

def fresh_root(until=None):
    # A timed-out device-side dump can finish after the host process dies.
    # New paths guarantee those late bytes can never satisfy a subsequent read.
    until = min(time.monotonic()+18, until if until is not None else float("inf"))
    last = "no successful dump"
    for attempt in range(4):
        if time.monotonic() >= until: break
        path = "/data/local/tmp/tenrate_stable_witness_" + uuid.uuid4().hex + ".xml"
        try:
            try:
                out = _ui_cmd(until, "shell", "uiautomator", "dump", path)
                message = (out.stdout+b" "+out.stderr).lower()
                if b"null root node" in message or b"could not get idle state" in message:
                    raise TransientDump("null root or non-idle hierarchy")
                if out.returncode or ("dumped to: "+path).encode() not in message:
                    raise RuntimeError("UI dump did not acknowledge fresh path")
                raw = _ui_cmd(until, "exec-out", "cat", path)
                if raw.returncode:
                    raise RuntimeError("fresh UI dump could not be read")
                root = ET.fromstring(raw.stdout)
                if root.tag != "hierarchy":
                    raise RuntimeError("unexpected UI dump root")
                if root.find("node") is None:
                    raise TransientDump("empty hierarchy")
                return root
            finally:
                # Best effort bounded cleanup; no wildcard or untrusted file path.
                if time.monotonic() < until:
                    try: _ui_cmd(until, "shell", "rm", "-f", path)
                    except (TransientDump, subprocess.TimeoutExpired): pass
        except (TransientDump, subprocess.TimeoutExpired, ET.ParseError) as err:
            last = type(err).__name__ + (": "+str(err) if isinstance(err, TransientDump) else "")
            if attempt < 3:
                time.sleep(min(.35, max(0, until-time.monotonic())))
    raise FreshUIUnavailable("no fresh UI hierarchy within retry budget: "+last)

def tree(until=None):
    return list(fresh_root(until).iter("node"))
def rect(n):
    m=re.fullmatch(r"\[(-?\d+),(-?\d+)\]\[(-?\d+),(-?\d+)\]",n.get("bounds",""))
    if m:
        a,b,c,d=map(int,m.groups())
        if c>a and d>b: return ((a+c)//2,(b+d)//2)
    return None
def wait_nodes(pred, sec=30):
    until=time.monotonic()+sec
    last = None
    while time.monotonic()<until:
        try:
            ns=[x for x in tree(until) if rect(x) and pred(x)]
        except FreshUIUnavailable as ex:
            # A transient inner fresh-read budget can end before the original control
            # deadline. Never retry a transport error or validate a late/stale XML.
            last = ex
        else:
            if ns and time.monotonic()<until: return ns
            last = None
        time.sleep(min(.6, max(0, until-time.monotonic())))
    raise RuntimeError("expected UI control unavailable") from last

def exact(n,*names):
    return n.get("text") in names or n.get("content-desc") in names
def tap(n): sh("input","tap",*rect(n)); time.sleep(.6)
def hit(*names,package=PKG):
    ns=wait_nodes(lambda n: n.get("package")==package and exact(n,*names))
    if len(set(rect(x) for x in ns))!=1: raise ValueError("ambiguous control: "+repr(names))
    tap(ns[0])
def visible(*names):
    return wait_nodes(lambda n:n.get("package")==PKG and exact(n,*names))
def await_gallery_index(expected, seconds=60, *, live=False):
    # Old APK fixture preparation only, not an app performance gate. The broadcast
    # acknowledges delivery, not completion of indexing or the provider's URI bytes.
    # A repeated file path may temporarily still identify the previous generation.
    until=time.monotonic()+seconds
    attempts=0
    def run(*args):
        remain=until-time.monotonic()
        if remain<=0: raise TimeoutError("media readiness deadline")
        return subprocess.check_output(
            ["adb","-s",os.environ["ANDROID_SERIAL"],*args],
            timeout=min(8,remain), stderr=subprocess.DEVNULL)
    last="unobserved"
    while time.monotonic()<until:
        attempts+=1
        try: rows=image_index(expected,run,live=True) if live else image_index(expected,run)
        except (TimeoutError, subprocess.TimeoutExpired):
            last="query-timeout"
        else:
            if len(rows)>1:
                raise ValueError("ambiguous dedicated MediaStore witness")
            if rows and rows[0]["mime"]!="image/png":
                raise ValueError("wrong dedicated MediaStore MIME")
            if rows and rows[0].get("matches_expected") is True and time.monotonic()<until:
                print("old_v5_gallery_ready=true source_sha256="+expected+
                      " attempts="+str(attempts), flush=True)
                return
            last="no-row" if not rows else "stale-bytes"
        time.sleep(min(.6,max(0,until-time.monotonic())))
    raise RuntimeError("MediaStore URI did not expose expected PNG within preparation budget: "+last)


def stage(file, *, live=False):
    path=PUBLIC+"/current-witness.png" if live else IMAGE
    content=pathlib.Path(file).read_bytes()
    if live and content!=png(1): raise ValueError("secondary input is not the current fixture")
    digest=hashlib.sha256(content).hexdigest()
    adb("push",file,path)
    if sh("sha256sum",path).split()[0]!=digest: raise ValueError("staged gallery hash mismatch")
    sh("am","broadcast","-a","android.intent.action.MEDIA_SCANNER_SCAN_FILE","-d","file://"+path)
    if live: await_gallery_index(digest,live=True)
    else: await_gallery_index(digest)

def refresh_picker_library():
    # Only this empty guest with the pinned old release. MediaStore may know
    # the new bytes before Photo Picker has updated its own media collection.
    if sh("getprop","ro.build.version.sdk")!="36": return
    guard()
    tool="/apex/com.android.mediaprovider/bin/media_provider"
    if sh("if test -x "+tool+"; then echo present; fi")!="present":
        print("old_v5_picker_cli=absent",flush=True)
        return
    help_text=sh(tool,"help")
    if "sync-library" not in help_text:
        print("old_v5_picker_cli=sync-unavailable",flush=True)
        return
    info=sh(tool,"cloud-provider","sync-library")
    if "Syncing" not in info or "Error:" in info:
        raise RuntimeError("Photo Picker provider did not acknowledge refresh")
    print("old_v5_picker_cli=refresh-requested",flush=True)
def thumbnail(n):
    pkg=n.get("package","")
    return (pkg in ("com.android.providers.media.module","com.google.android.providers.media.module","com.android.providers.media","com.google.android.photopicker","com.android.photopicker")) and n.get("resource-id","").rsplit("/",1)[-1] in ("icon_thumbnail","media_thumbnail","thumbnail")

def wait_photo(phase, sec=30):
    idx={PAST:0,LIVE:1}[phase]
    expected=hashlib.sha256(png(idx)).hexdigest()
    until=time.monotonic()+sec
    last="no-system-picker"
    no_tile=0
    reopen="available"
    def input_once(*args):
        # An input timeout is indeterminate. Never retry a back/tap.
        try: run("shell","input",*args)
        except (subprocess.TimeoutExpired,TransientDump) as err:
            raise RuntimeError("uncertain old-picker input") from err
    def run(*args):
        ret=_ui_cmd(until,*args)
        if ret.returncode: raise RuntimeError("old picker read did not succeed")
        return ret.stdout
    while time.monotonic()<until:
        try:
            ns=tree(until)
            _remaining(until)
            if reopen=="await-editor":
                # Android 16 may open the picker before its visual index catches
                # up with MediaStore. Return only to the very same old editor.
                buttons=[n for n in ns if n.get("package")==PKG and rect(n) and
                         exact(n,"图片","Image","Photo","图片库","添加图片")]
                if (len({rect(n) for n in buttons})==1 and any(n.get("package")==PKG and
                    n.get("class","").endswith("EditText") and exact(n,phase) for n in ns)):
                    reopen="done"
                    input_once("tap",*map(str,rect(buttons[0])))
                time.sleep(min(.3,max(0,until-time.monotonic())))
                continue
            pics=[n for n in ns if rect(n) and thumbnail(n)]
            if pics:
                if idx==1 and any(n.get("package")==witness.TAGGED_PROVIDER for n in pics) and run("shell","getprop","ro.build.version.sdk").strip()==b"36":
                    if len(pics)>2: raise ValueError("unexpected media outside the two old UI fixtures")
                    pkg=witness.TAGGED_PROVIDER
                    if len(pics)==2 and witness.in_focus(run("shell","dumpsys","window"),pkg):
                        current=witness.live_pair(pics,run("exec-out","screencap"))
                        if current is not None:
                            past=image_index(hashlib.sha256(png(0)).hexdigest(),run)
                            live=image_index(expected,run,live=True)
                            if (len(past)!=1 or len(live)!=1 or past[0]["id"]==live[0]["id"] or
                                not all(row.get("mime")=="image/png" and row.get("matches_expected") is True for row in past+live)):
                                raise ValueError("tagged picker source generations are not unique and exact")
                            if witness.in_focus(run("shell","dumpsys","window"),pkg):
                                _remaining(until)
                                print("old_v5_picker_exact_live_pair=true",flush=True)
                                return current,witness.FOUND[1]
                    last="no-unique-pinned-pair"
                    time.sleep(min(.5,max(0,until-time.monotonic())))
                    continue
                if len(pics)!=1: raise ValueError("dedicated picker did not contain exactly one photo")
                return pics[0],witness.FOUND[0]
            pkg=witness.package(ns)
            if pkg and run("shell","getprop","ro.build.version.sdk").strip()==b"36":
                if not witness.in_focus(run("shell","dumpsys","window"),pkg):
                    last="picker-not-focused"
                else:
                    picks=witness.color_tiles(ns,run("exec-out","screencap"),pkg,idx)
                    if len(picks)>1: raise ValueError("ambiguous visible fixture color tiles")
                    if picks:
                        rows=image_index(expected,run,live=(idx==1))  # current generation, not an old cached thumbnail
                        if len(rows)>1: raise ValueError("ambiguous scoped fixture rows")
                        if rows and rows[0].get("mime")=="image/png" and rows[0].get("matches_expected") is True:
                            _remaining(until)
                            return picks[0],witness.FOUND[1]
                        last="visible-tile-but-source-not-current"
                    else:
                        last="no-visible-matching-color-tile"
                        no_tile+=1
                        if no_tile>=2 and reopen=="available":
                            # Re-open once only after a second absent visual scan,
                            # unchanged source bytes and a last-moment focus check.
                            rows=image_index(expected,run,live=(idx==1))
                            if (len(rows)==1 and rows[0].get("mime")=="image/png" and rows[0].get("matches_expected") is True
                                and witness.in_focus(run("shell","dumpsys","window"),pkg)):
                                reopen="await-editor"
                                input_once("keyevent","KEYCODE_BACK")
                                last="waiting-for-original-editor"
        except (FreshUIUnavailable,TransientDump,subprocess.TimeoutExpired):
            last="transient-read"
        time.sleep(min(.6,max(0,until-time.monotonic())))
    raise RuntimeError("expected picker witness unavailable: "+last)


def choose(phase, observe=None):
    hit("图片","Image","Photo","图片库","添加图片")
    try:
        pic,event=wait_photo(phase)
    except Exception:
        if observe:
            try: observe(phase, "thumbnail-failure")
            except Exception as err: print("failure capture unavailable:", type(err).__name__, file=sys.stderr)
        raise
    if observe: observe(phase, event)
    provider=pic.get("package"); tap(pic)
    ns=wait_nodes(lambda n:n.get("package")==provider and (n.get("resource-id","").rsplit("/",1)[-1] in ("button_add","button_done","done_button","add_button") or re.fullmatch(r"(?:Add|Done|添加|完成)(?:\s*[\(（]1[\)）])?", n.get("text",""),re.I)))
    if len(set(rect(x) for x in ns))!=1: raise ValueError("ambiguous picker confirmation")
    tap(ns[0])
def image_note(title, observe=None):
    hit("新建","New"); fields=wait_nodes(lambda n:n.get("package")==PKG and n.get("class","").endswith("EditText"))
    fields.sort(key=lambda n:rect(n)[1]); tap(fields[0])
    # The pinned, old editor can miss characters when the whole mixed-case
    # synthetic title is delivered before its first layout. Type it once.
    if title not in (PAST,LIVE): raise ValueError("unexpected old fixture")
    def title_field(n):
        return (n.get("package")==PKG and n.get("class","").endswith("EditText")
                and n.get("focused")=="true" and n.get("enabled")=="true")
    target=wait_nodes(title_field)
    if len(target)!=1 or target[0].get("text",""):
        raise ValueError("Expected a single focused empty old title")
    for size,char in enumerate(title,1):
        sh("input","text",char)
        # This is untimed preparation of the old release only. Do not insert
        # another code point until the real editor acknowledges the full prefix.
        # Never resend on a lost acknowledgement or correct the stored bytes.
        active=wait_nodes(lambda n:title_field(n) and n.get("text")==title[:size],12)
        if len(active)!=1: raise ValueError("ambiguous old title prefix")
        print("old_v5_title_ack="+str(size),flush=True)
    print("old_v5_title_sent="+("history" if title==PAST else "live"), flush=True)
    visible(title); choose(title, observe); visible(title)
    hit("完成","Done"); visible("最近便签","Recent notes")
    # Real old release may batch persistence/snapshots. Wait before changing our source.
    time.sleep(6)
def seed(d, observe=None):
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
    stage(d/"historical.png"); refresh_picker_library(); image_note(PAST, observe)
    time.sleep(47)  # allow the old stable snapshot cadence before the next durable change
    # A fresh media row keeps the original archive thumbnail from being
    # offered as the current selection. Keep both original file hashes.
    split=sh("getprop","ro.build.version.sdk")=="36"
    stage(d/"live.png",live=split); refresh_picker_library(); image_note(LIVE, observe)
    # .14 retention policy can depend on durable revision cadence, not merely UI visibility.
    time.sleep(47)
    archive_old_note(observe)
    time.sleep(5)
    print("stable_old_ui_fixture_actions=completed (baseline oracle still required)")

ARCHIVE_STEPS=("open-archive","verify-archive-editor","open-more","select-delete",
               "verify-move-dialog","confirm-move","verify-recent","open-trash",
               "verify-trash-note","select-purge","verify-purge-dialog","confirm-purge")

def archive_old_note(observe=None):
    def purge():
        ns=tree()
        # A single synthetic archive title and a single permanent-delete control must
        # coexist; never act on the live note or on the empty-trash command.
        if (not any(n.get("package")==PKG and exact(n,PAST) and rect(n) for n in ns) or
            any(n.get("package")==PKG and exact(n,LIVE) and rect(n) for n in ns)):
            raise ValueError("wrong synthetic trash row")
        buttons=[n for n in ns if n.get("package")==PKG and exact(n,"彻底删除","Delete permanently") and rect(n)]
        if len(buttons)!=1: raise ValueError("must see one synthetic trash row with one delete control")
        tap(buttons[0])
    ops=(
        lambda: viewport.reveal(sys.modules[__name__],"archive"),
        lambda: wait_nodes(lambda n:n.get("package")==PKG and n.get("class","").endswith("EditText") and exact(n,PAST)),
        lambda: hit("更多","More"),
        lambda: viewport.reveal(sys.modules[__name__],"menu"),
        lambda: visible("移入回收站","Move to trash"),
        lambda: hit("确认","Confirm"),
        lambda: visible("最近便签","Recent notes"),
        lambda: hit("回收站","Trash"),
        lambda: visible(PAST),
        purge,
        lambda: visible("彻底删除","Delete permanently"),
        lambda: hit("确认","Confirm"))
    for label,op in zip(ARCHIVE_STEPS,ops,strict=True):
        print("old_v5_archive_step=begin:"+label,flush=True)
        try: op()
        except Exception:
            if observe:
                try: observe("fixture","failed-"+label)
                except Exception as err: print("failure capture unavailable:",type(err).__name__,file=sys.stderr)
            print("old_v5_archive_step=failed:"+label,flush=True)
            raise
        print("old_v5_archive_step=done:"+label,flush=True)

if __name__=="__main__":
    cmd, path=sys.argv[1:]; d=pathlib.Path(path)
    if cmd=="generate": create(d)
    elif cmd=="seed": seed(d)
    else: raise SystemExit(2)
