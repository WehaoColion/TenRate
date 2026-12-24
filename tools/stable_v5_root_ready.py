#!/usr/bin/env python3
"""Old-fixture setup only. No global reconnect, reinstall, emulator reset or data writes."""
import os
import re
import subprocess
import sys
import time

CLOSED = {"adb: device offline", "adb: unable to connect for root: device offline",
          "adb: unable to connect for root: closed", "adb: error: closed",
          "adb: error: device offline", "error: closed", "error: device offline"}

def establish(api, serial, run, now=time.monotonic, sleep=time.sleep):
    if api not in ("35", "36") or not re.fullmatch(r"emulator-[0-9]+", serial):
        raise ValueError("expected a dedicated API35/36 AVD")
    deadline=now()+35
    def call(*args):
        budget=min(5,deadline-now())
        if budget<=0: raise TimeoutError("old AVD root setup deadline")
        result=run(["adb","-s",serial,*args],capture_output=True,text=True,timeout=budget)
        s=(result.stdout+"\n"+result.stderr).strip()
        if result.returncode:
            if s in CLOSED: raise ConnectionError("ADB closed")
            raise RuntimeError("unsupported ADB error while requesting "+args[0])
        return s
    boot=None
    requests=0
    unconfirmed=False
    while now()<deadline:
        try:
            # Also check the current UID after a lost root acknowledgement, before retrying root.
            if call("shell","getprop","ro.build.version.sdk")!=api:
                raise ValueError("unexpected API")
            if (call("shell","getprop","ro.boot.qemu")!="1" and
                call("shell","getprop","ro.kernel.qemu")!="1"):
                raise ValueError("unexpected device")
            b=call("shell","cat","/proc/sys/kernel/random/boot_id")
            if (not re.fullmatch(r"[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}",b)
                or (boot is not None and boot!=b)): raise ValueError("AVD boot identity changed")
            boot=b
            uid=call("shell","id","-u")
            if uid=="0" and now()<deadline: return
            if uid!="2000": raise ValueError("unexpected shell UID")
            if unconfirmed:
                # Unknown zero-exit reply never authorizes another root request.
                # Only a fresh same-boot UID=0 can confirm a lost acknowledgement.
                sleep(min(1,max(0,deadline-now())))
                continue
            if requests>=3: raise RuntimeError("old AVD did not switch to root")
            requests+=1
            ack=call("root")
            if ack not in ("restarting adbd as root","adbd is already running as root"):
                if any(x in ack.lower() for x in ("unauthorized", "not allowed", "permission denied",
                                                   "cannot run as root", "authentication", "more than one")):
                    raise RuntimeError("ADB explicitly refused the root request")
                # Some platform-tools builds lose or append text to a successful
                # response during the daemon restart. stdout/rc do not prove root.
                # Do not echo arbitrary transport text and never issue root again
                # on this path. Recheck only pinned API, qemu, boot ID, real UID.
                unconfirmed=True
                print("old_v7_root_ack=unconfirmed awaiting_same_boot_uid=true", flush=True)
        except (ConnectionError,subprocess.TimeoutExpired):
            pass
        sleep(min(1,max(0,deadline-now())))
    raise RuntimeError("old AVD root readiness deadline exceeded")

if __name__=="__main__":
    if os.environ.get("GITHUB_ACTIONS")!="true": raise SystemExit("Actions only")
    establish(sys.argv[1],os.environ["ANDROID_SERIAL"],subprocess.run)
    print("old_v5_adb_root_ready=true")
