"""Host replay of old-fixture actions only; not Android upgrade acceptance."""
import contextlib
import io
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import Mock, patch
import xml.etree.ElementTree as ET
import android_stable_v5_ui_fixture as f
import stable_v5_fixture_viewport as v
import stable_v5_preflight as diag
import stable_v5_root_ready as root_check

SERIAL="emulator-5554"
BOOT="00112233-4455-6677-8899-aabbccddeeff"

def node(parent,label="",bounds="[0,0][1000,1900]",pkg=f.PKG,**attrs):
    return ET.SubElement(parent,"node",attrib=dict({"package":pkg,"enabled":"true","bounds":bounds,"text":label},**attrs))

def panel(*,target=None, scroll="true",labels=("最近便签","新建","回收站"),pkg=f.PKG):
    root=ET.Element("hierarchy");top=node(root,pkg=pkg); holder=node(top,scrollable=scroll,pkg=pkg)
    for s in labels:node(holder,s,pkg=pkg)
    if target:
        card=node(holder,bounds="[50,600][950,1000]",clickable="true",pkg=pkg)
        node(card,target,bounds="[80,605][750,653]",pkg=pkg)
    return root,holder

class Clock:
    def __init__(self):self.t=0
    def monotonic(self):return self.t
    def sleep(self,n): self.t+=max(.01,n)

class ViewportTests(unittest.TestCase):
    def test_only_verified_menu_and_archive_scroll(self):
        r,_=panel()
        self.assertEqual(v.view_action(r,f.PKG,"archive",None)[0],"swipe")
        self.assertIsNone(v.view_action(r,f.PKG,"menu",None))
        r,_=panel(target="删除便签",labels=("纸张与分类","转写"))
        self.assertEqual(v.view_action(r,f.PKG,"menu",None)[:2],("tap",(415,629)))
    def test_offscreen_requires_verified_prior_list_then_exact_target(self):
        r,_=panel(); region=v.view_action(r,f.PKG,"archive",None)[2]
        r,_=panel(target=f.PAST,labels=(f.LIVE,))
        self.assertIsNone(v.view_action(r,f.PKG,"archive",None))
        self.assertEqual(v.view_action(r,f.PKG,"archive",region)[0],"tap")
    def test_fit_on_screen_can_tap_but_never_swipe(self):
        r,_=panel(target=f.PAST,scroll="false");self.assertEqual(v.view_action(r,f.PKG,"archive",None)[0],"tap")
        r,_=panel(scroll="false");self.assertIsNone(v.view_action(r,f.PKG,"archive",None))
    def test_wrong_package_lookalikes_and_inert_text_never_tapped(self):
        r,_=panel(target=f.PAST,pkg="x.other");self.assertIsNone(v.view_action(r,f.PKG,"archive",None))
        r,h=panel();node(h,f.PAST);self.assertEqual(v.view_action(r,f.PKG,"archive",None)[0],"swipe")
        r,_=panel(target=f.PAST,labels=("纸张与分类","转写"));self.assertIsNone(v.view_action(r,f.PKG,"archive",None))
    def test_duplicate_targets_and_regions_fail_closed(self):
        r,h=panel(target=f.PAST)
        node(h,f.PAST,bounds="[10,1200][800,1300]",clickable="true")
        with self.assertRaisesRegex(ValueError,"ambiguous actionable"):v.view_action(r,f.PKG,"archive",None)
        r,h=panel();h2=node(r.find("node"),scrollable="true")
        for s in ("最近便签","新建"):node(h2,s)
        with self.assertRaisesRegex(ValueError,"ambiguous old fixture"):v.view_action(r,f.PKG,"archive",None)
    def test_missing_dialog_target_never_more_than_two_swipes(self):
        clock=Clock();r,_=panel(labels=("纸张与分类","转写")); cmd=Mock(return_value=Mock(returncode=0))
        with patch.object(v,"time",clock),patch.object(f,"fresh_root",return_value=r),patch.object(f,"_ui_cmd",cmd):
            with self.assertRaisesRegex(RuntimeError,"unavailable"):v.reveal(f,"menu")
        self.assertEqual([c.args[3] for c in cmd.call_args_list],["swipe"]*2)
        self.assertLessEqual(clock.t,30.02)
    def test_late_ui_and_uncertain_input_never_repeat(self):
        clock=Clock();r,_=panel(target=f.PAST)
        def late(dead):clock.t=dead;return r
        with patch.object(v,"time",clock),patch.object(f,"fresh_root",side_effect=late),patch.object(f,"_ui_cmd") as cmd:
            with self.assertRaises(RuntimeError):v.reveal(f,"archive")
            cmd.assert_not_called()
        with patch.object(f,"fresh_root",return_value=r),patch.object(f,"_ui_cmd",return_value=Mock(returncode=1)) as cmd:
            with self.assertRaisesRegex(RuntimeError,"not acknowledged"):v.reveal(f,"archive")
            self.assertEqual(cmd.call_count,1)
    def test_first_failed_step_is_named_and_later_actions_do_not_run(self):
        obs=Mock()
        with patch.object(v,"reveal"),patch.object(f,"wait_nodes",return_value=[]),patch.object(f,"hit",side_effect=RuntimeError("no button")) as h,contextlib.redirect_stdout(io.StringIO()) as out:
            with self.assertRaisesRegex(RuntimeError,"no button"):f.archive_old_note(obs)
            obs.assert_called_once_with("fixture","failed-open-more");self.assertEqual(h.call_count,1)
        self.assertIn("old_v5_archive_step=failed:open-more",out.getvalue())
    def test_single_failure_receipt_has_only_allowlisted_labels(self):
        r,h=panel(target=f.PAST);node(h,"not for export",**{"content-desc":"private"})
        with tempfile.TemporaryDirectory() as tmp:
            raw=Path(tmp)/"raw";raw.mkdir();out=Path(tmp)/"out";out.mkdir();obs=diag.Observer(None,raw,out)
            with patch.object(f,"guard"),patch.object(f,"sh",return_value="35"),patch.dict(os.environ,{"GITHUB_SHA":"a"*40}),patch.object(diag,"focus",return_value=[f.PKG+"/.MainActivity"]),patch.object(diag,"binary_adb",return_value=f.png(1)),patch.object(f,"fresh_root",return_value=r),contextlib.redirect_stdout(io.StringIO()) as log:
                obs("fixture","failed-open-more");obs("fixture","failure")
            self.assertEqual(len(list(out.iterdir())),1);self.assertEqual({p.suffix for p in raw.iterdir()},{".png",".xml"})
            data=json.loads(next(out.glob("*.json")).read_text());self.assertIn("past",data["hierarchy"]["fixture_markers"])
            self.assertNotIn("not for export",log.getvalue());self.assertNotIn("private",log.getvalue())
    def test_api36_picker_profile_discloses_no_unknown_descriptions(self):
        pkg="com.google.android.photopicker";r,h=panel(pkg=pkg,labels=("Photos","Albums"))
        node(h,"secret date",pkg=pkg,**{"content-desc":"private name","clickable":"true","class":"android.view.View"})
        data=diag.picker_semantics(r);self.assertEqual(data["markers"],["albums","photos"])
        self.assertNotIn("secret",str(data));self.assertNotIn("private",str(data))
        self.assertIn(["View",True,False,False,True,True,1],data["profiles"])

class RootReadinessTests(unittest.TestCase):
    def run_steps(self,root=(),uids=("2000","0"),boots=(BOOT,),api="36",qemu="1"):
        uids=iter(uids);boots=iter(boots);script=iter(root);clock=Clock();self.calls=[];last_boot=BOOT
        def run(args,**kw):
            nonlocal last_boot
            self.assertGreater(kw["timeout"],0);self.assertLessEqual(kw["timeout"],5)
            self.assertEqual(args[:3],["adb","-s",SERIAL]);cmd=tuple(args[3:]);self.calls.append(cmd)
            if cmd==("root",): rc,s=next(script)
            elif cmd==("shell","getprop","ro.build.version.sdk"):rc,s=0,api
            elif cmd[:2]==("shell","getprop"):rc,s=0,qemu
            elif cmd[:2]==("shell","cat"):last_boot=next(boots,last_boot);rc,s=0,last_boot
            elif cmd[:2]==("shell","id"):rc,s=0,next(uids,"2000")
            else:self.fail("unexpected ADB operation "+str(cmd))
            return subprocess.CompletedProcess(args,rc,"" if rc else s,s if rc else "")
        root_check.establish("36",SERIAL,run,clock.monotonic,clock.sleep)
    def test_root_restart_closed_then_recheck_uid_no_duplicate_root(self):
        self.run_steps([(1,"adb: unable to connect for root: closed")]);self.assertEqual(self.calls.count(("root",)),1)
    def test_closed_before_root_takes_effect_retries_same_boot(self):
        self.run_steps([(1,"adb: unable to connect for root: closed"),(0,"restarting adbd as root")],("2000","2000","0"))
        self.assertEqual(self.calls.count(("root",)),2)
    def test_success_exit_without_expected_ack_requires_same_boot_real_root(self):
        for ack in ("", "restarting adbd as root\nadb: waiting for device to reconnect",
                    "unknown build response"):
            with self.subTest(ack=ack):
                self.run_steps([(0,ack)],("2000","2000","0"))
                self.assertEqual(self.calls.count(("root",)),1)
                self.assertEqual(self.calls[-1],("shell","id","-u"))
        with self.assertRaisesRegex(ValueError,"identity changed"):
            self.run_steps([(0,"")],boots=(BOOT,"b"+BOOT[1:]))
        with self.assertRaisesRegex(RuntimeError,"deadline exceeded"):
            self.run_steps([(0,"")],())
        self.assertEqual(self.calls.count(("root",)),1)
    def test_root_restart_plain_offline_then_recheck_uid(self):
        for msg in ("adb: device offline","adb: unable to connect for root: device offline"):
            self.run_steps([(1,msg)])
            self.assertEqual(self.calls.count(("root",)),1)
    def test_unchanged_shell_capped_at_three_root_requests(self):
        with self.assertRaisesRegex(RuntimeError,"did not switch"):self.run_steps([(1,"error: closed")]*3,())
        self.assertEqual(self.calls.count(("root",)),3)
    def test_unchanged_pinning_and_refusal_guards(self):
        for kwargs in (dict(api="35"),dict(qemu="0"),dict(uids=("10123",))):
            with self.subTest(kwargs=kwargs),self.assertRaises(ValueError):self.run_steps(**kwargs)
            self.assertNotIn(("root",),self.calls)
        with self.assertRaisesRegex(ValueError,"identity changed"):self.run_steps([(0,"restarting adbd as root")],boots=(BOOT,"b"+BOOT[1:]))
        for reply in ((1,"device unauthorized"),(0,"adbd cannot run as root in production builds")):
            with self.assertRaises(RuntimeError):self.run_steps([reply])
            self.assertEqual(self.calls.count(("root",)),1)
    def test_rooted_device_never_issues_root(self):
        self.run_steps(uids=("0",));self.assertNotIn(("root",),self.calls)
    def test_persistent_closed_transport_is_bounded_without_global_reconnect(self):
        clock=Clock();calls=[]
        def closed(args,**kw):calls.append(args);return subprocess.CompletedProcess(args,1,"","error: closed")
        with self.assertRaisesRegex(RuntimeError,"deadline exceeded"):
            root_check.establish("35",SERIAL,closed,clock.monotonic,clock.sleep)
        self.assertEqual(clock.t,35);self.assertTrue(all(c[:3]==["adb","-s",SERIAL] for c in calls))
