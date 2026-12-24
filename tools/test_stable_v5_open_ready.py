#!/usr/bin/env python3
"""Host only: strict UI/state-machine replays; no API 35/36 or migration result."""
import unittest
import xml.etree.ElementTree as ET
from unittest.mock import patch
import stable_v5_open_ready as s

def node(parent, text="", bounds="[0,0][500,900]", **attrs):
    d = {"package":s.ui.PKG,"text":text,"enabled":"true","bounds":bounds}
    d.update(attrs)
    return ET.SubElement(parent,"node",d)

def window():
    r=ET.Element("hierarchy")
    return r,node(r)

def dock(names=None, active=True, duplicate=False, en=False, merge=False):
    r,app=window()
    labels=[n[1 if en else 0] for n in s.DOCK] if names is None else names
    for i,lab in enumerate(labels):
        parent=node(app,bounds="[%d,800][%d,855]"%(100*i,100*i+91),clickable=str(active).lower(),text=lab if merge else "")
        if not merge: node(parent,text=lab,bounds="[%d,825][%d,850]"%(100*i+5,100*i+77))
    if duplicate: node(app,text=labels[1],bounds="[1,120][90,160]",clickable="true")
    return r

def home(title=s.ui.LIVE, recent="最近便签", create="新建", pkg=None):
    r,app=window()
    if pkg: app.set("package",pkg)
    for i,label in enumerate((title,recent,create)):
        if label: node(app,label,"[1,%d][450,%d]"%(i*30,i*30+26))
    return r

class Clock:
    def __init__(self): self.t=0.
    def now(self): return self.t
    def advance(self,x): self.t+=max(x,0.001)

class OpenAfterRestore(unittest.TestCase):
    def test_dock_derived_from_enabled_clickable_controls(self):
        self.assertEqual(s.snapshot(dock()), (False,(145,827)))
        self.assertEqual(s.snapshot(dock(en=True,merge=True)), (False,(145,827)))
    def test_shell_labels_not_actionable(self):
        self.assertEqual(s.snapshot(dock(active=False)),(False,None))
        self.assertEqual(s.snapshot(dock(names=[n[0] for n in s.DOCK[:4]])),(False,None))
    def test_rejects_ambiguous_or_disabled_or_foreign(self):
        self.assertEqual(s.snapshot(dock(duplicate=True)),(False,None))
        for k,v in [("enabled","false"),("visible-to-user","false"),("package","com.other")]:
            d=dock();d[0][1].set(k,v)
            self.assertEqual(s.snapshot(d),(False,None))
    def test_requires_separate_ordered_dock_targets(self):
        d=dock();d[0][1].set("bounds","[5,801][200,858]")
        self.assertEqual(s.snapshot(d),(False,None))
        d=dock();d[0][1].set("bounds","[100,300][191,600]");d[0][1][0].set("bounds","[110,305][180,345]")
        self.assertEqual(s.snapshot(d),(False,None))
    def test_requires_real_foreground_and_note_home(self):
        self.assertEqual(s.snapshot(home()),(True,None))
        self.assertEqual(s.snapshot(home(recent="Recent notes",create="New")),(True,None))
        for h in [home(s.ui.PAST),home(recent="回收站"),home(create=""),home(pkg="android")]:
            self.assertNotEqual(s.snapshot(h),(True,None))
    def test_single_tap_after_two_fresh_docks(self):
        clock=Clock(); taps=[]; seq=iter([dock(active=False),dock(),dock(),dock(),home()])
        s.drive(lambda end:next(seq),lambda *p:taps.append(p),clock.now,clock.advance)
        self.assertEqual(taps,[(145,827)])
    def test_never_tap_if_already_in_notes(self):
        clock=Clock(); s.drive(lambda end:home(),lambda *p:self.fail("tap"),clock.now,clock.advance)
    def test_inert_and_missing_case_time_out(self):
        for d,expected in [(dock(active=False),0),(dock(),1),(home(s.ui.PAST),0)]:
            clock=Clock();taps=[]
            with self.assertRaisesRegex(RuntimeError,"live witness"):
                s.drive(lambda end:d,lambda *p:taps.append(p),clock.now,clock.advance)
            self.assertEqual(len(taps),expected)
    def test_late_read_cannot_pass_or_tap(self):
        clock=Clock()
        def late(end): clock.t=end;return home()
        with self.assertRaisesRegex(RuntimeError,"deadline"):
            s.drive(late,lambda *p:self.fail("tap"),clock.now,clock.advance)
    def test_disconnected_read_not_retried_as_success(self):
        def lost(end): raise RuntimeError("device offline")
        with self.assertRaisesRegex(RuntimeError,"offline"):
            s.drive(lost,lambda *p:self.fail("tap"))
    def test_no_physical_device_or_stable_candidate(self):
        for serial,h in [("physical","a"*64),("emulator-5554",s.ui.OLD)]:
            with patch.dict(s.os.environ,{"GITHUB_ACTIONS":"true","ANDROID_SERIAL":serial,"NEW_SHA":h}),patch.object(s.ui,"sh") as sh:
                with self.assertRaises(ValueError): s.main()
                sh.assert_not_called()
    def test_original_byte_oracles_and_cold_start_receipts(self):
        from pathlib import Path
        ts=Path(__file__).resolve().parent
        run=(ts/"android_stable_v5_signed_upgrade.sh").read_text()
        opened=run.split('elif [[ $1 == open-check ]]; then')[1]
        self.assertLess(opened.index("stopped"),opened.index("am start -W"))
        self.assertLess(opened.index("stable_v5_open_ready.py"),opened.index("am force-stop"))
        self.assertIn('compare "$tmp/base" "$tmp/current" "$phase"',opened)
        ci=(ts/"android_stable_v5_ui_ci.sh").read_text()
        self.assertIn("upgrade open-check open-check",ci)
        self.assertIn('candidate_sha=$NEW_SHA same_process=true',ci)
if __name__=="__main__": unittest.main()
