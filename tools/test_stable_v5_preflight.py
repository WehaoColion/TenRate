#!/usr/bin/env python3
"""Host replays only. These are not API 35/36, application, or upgrade test results."""
import hashlib
from pathlib import Path
import shlex
from subprocess import CompletedProcess, TimeoutExpired
import tempfile
import unittest
from unittest.mock import patch
import xml.etree.ElementTree as ET

import android_stable_v5_ui_fixture as f
import stable_v5_preflight as diag
from test_stable_v5_fixture_actions import ViewportTests, RootReadinessTests
from test_stable_v5_picker_witness import PickerWitnessTests

XML=b'<hierarchy rotation="0"><node package="com.android.photopicker" resource-id="x:id/icon_thumbnail" class="Image" bounds="[0,1][21,24]" text="secret" content-desc="private"/></hierarchy>'
def proc(o=b"",e=b"",rc=0):
    return CompletedProcess([],rc,o,e)

class Dumps(unittest.TestCase):
    def run_script(self, cases, func=None):
        log=[]; pos=-1
        def fake(until, cmd, op, *args):
            nonlocal pos
            path=args[-1]
            log.append((cmd,op,path))
            if op=="uiautomator":
                pos+=1; case=cases[pos]
                if case=="null": return proc(e=b"ERROR: null root node returned by UiTestAutomationBridge.")
                if case=="late": raise TimeoutExpired("uiautomator",1)
                if case=="stale": return proc(b"UI hierarchy dumped to: /wrong.xml")
                if case=="disconnect": return proc(e=b"error: device offline",rc=1)
                return proc(b"UI hierchary dumped to: "+path.encode()+b"\n")
            if op=="cat":
                return proc(XML if cases[pos]=="valid" else cases[pos])
            if op=="rm": return proc()
            self.fail("unexpected operation")
        with patch.object(f,"_ui_cmd",side_effect=fake), patch.object(f.time,"sleep"):
            (func or (lambda: self.assertEqual(f.tree()[0].get("text"),"secret")))()
        self.log=log
        return [p for _,op,p in log if op=="uiautomator"]
    def test_null_root_then_valid(self):
        paths=self.run_script(["null","valid"])
        self.assertEqual(len(set(paths)),2)
        self.assertEqual([p for _,op,p in self.log if op=="cat"],paths[1:])
    def test_late_incomplete_empty_then_valid(self):
        paths=self.run_script(["late",b"<hierarchy",b"<hierarchy/>","valid"])
        self.assertEqual(len(set(paths)),4)
        self.assertEqual([p for _,op,p in self.log if op=="rm"],paths)
    def test_four_nulls_exhaust_without_cat(self):
        with self.assertRaisesRegex(RuntimeError,"retry budget"):
            self.run_script(["null"]*4)
    def test_wrong_root_is_fatal(self):
        with self.assertRaisesRegex(RuntimeError,"unexpected UI dump root"):
            self.run_script([b"<other/>"])
    def test_transport_failure_not_a_transient_or_valid_ui(self):
        with self.assertRaisesRegex(RuntimeError,"acknowledge"):
            self.run_script(["disconnect"])
    def test_acknowledging_old_file_is_fatal(self):
        with self.assertRaisesRegex(RuntimeError,"acknowledge"):
            self.run_script(["stale"])
    def test_shared_deadline_never_starts_an_expired_attempt(self):
        with patch.object(f,"_ui_cmd") as run:
            with self.assertRaisesRegex(RuntimeError,"retry budget"): f.tree(0)
            run.assert_not_called()

class Receipts(unittest.TestCase):
    def test_only_exact_thumbnails_remain_allowed(self):
        node=next(ET.fromstring(XML).iter("node"))
        self.assertTrue(f.thumbnail(node))
        for attr,value in [("package","com.android.documentsui"),("resource-id","x:id/mystery")]:
            n=ET.fromstring(ET.tostring(node)); n.set(attr,value)
            self.assertFalse(f.thumbnail(n))
    def test_ambiguity_never_taps(self):
        with patch.object(f,"hit"),patch.object(f,"tree",return_value=[ET.fromstring(XML)[0],ET.fromstring(XML)[0]]),patch.object(f,"tap") as t:
            with self.assertRaisesRegex(ValueError,"exactly one"): f.choose(f.LIVE)
            t.assert_not_called()
    def test_shape_omits_text_and_desc(self):
        shape=diag.public_shape(ET.fromstring(XML))
        self.assertEqual(shape,[["com.android.photopicker","Image","x:id/icon_thumbnail",1]])
    def test_screenshot_rejects_truncation(self):
        b=f.png(1)
        self.assertEqual(diag.png_info(b)["sha256"],hashlib.sha256(b).hexdigest())
        with self.assertRaises(ValueError): diag.png_info(b[:-5])
    def test_exact_image_index_scoped_query_and_stale_bytes(self):
        hist,live=f.png(0),f.png(1)
        reply=("Row: 0 _id=12, _size=%s, mime_type=image/png"%len(hist)).encode()
        with patch.object(diag,"binary_adb",side_effect=[reply,hist]) as run:
            r=diag.image_index(hashlib.sha256(live).hexdigest())[0]
            self.assertFalse(r["matches_expected"])
            where=run.call_args_list[0].args[-1]
            self.assertEqual(shlex.split(where),["relative_path='Pictures/TenRateStableWitness/' AND _display_name='witness.png'"])
            self.assertEqual(run.call_args_list[1].args[-1],"content://media/external/images/media/12")
    def test_exact_image_index_ok(self):
        b=f.png(1)
        with patch.object(diag,"binary_adb",side_effect=[("Row: 0 _id=3, _size=%s, mime_type=image/png"%len(b)).encode(),b]):
            self.assertTrue(diag.image_index(hashlib.sha256(b).hexdigest())[0]["matches_expected"])
    def test_missing_duplicate_malformed_separate(self):
        for reply,n in [(b"No result found.",0),(b"Row: 0 _id=1, _size=2, mime_type=image/png\nRow: 1 _id=3, _size=2, mime_type=image/png",2)]:
            with patch.object(diag,"binary_adb",return_value=reply) as run:
                self.assertEqual(len(diag.image_index("unused")),n)
                self.assertEqual(run.call_count,1)
        for reply in (b"",b"Error: permission denied"):
            with patch.object(diag,"binary_adb",return_value=reply):
                with self.assertRaises(ValueError): diag.image_index("unused")
    def test_raw_evidence_kept_out_of_report(self):
        with tempfile.TemporaryDirectory() as t:
            root=Path(t); png=root/"png"; raw=root/"raw"; out=root/"out"
            f.create(png); raw.mkdir(); out.mkdir(); obs=diag.Observer(png,raw,out)
            with patch.object(f,"guard"),patch.object(f,"sh",return_value="36"),patch.dict("os.environ",{"GITHUB_SHA":"a"*40}),patch.object(diag,"focus",return_value=["com.android.photopicker/.Activity"]),patch.object(diag,"binary_adb",return_value=f.png(0)),patch.object(f,"fresh_root",return_value=ET.fromstring(XML)),patch.object(diag,"image_index",return_value=[{"matches_expected":True, "mime":"image/png"}]):
                obs(f.LIVE,"thumbnail-found")
            self.assertTrue(obs.good["live"])
            self.assertEqual(sorted(p.suffix for p in raw.iterdir()),[".png",".xml"])
            self.assertTrue(next(out.iterdir()).suffix==".json")
            self.assertNotIn("secret",next(out.iterdir()).read_text())
            self.assertNotIn("private",next(out.iterdir()).read_text())
    def test_old_only_guard_precedes_capture(self):
        obs=diag.Observer(None,None,None)
        with patch.object(f,"guard",side_effect=ValueError("not official")),patch.object(diag,"binary_adb") as capture:
            with self.assertRaises(ValueError): obs(f.PAST,"thumbnail-found")
            capture.assert_not_called()


class MockClock:
    def __init__(self): self.now=0.
    def monotonic(self): return self.now
    def sleep(self,d): self.now+=max(d,.001)


class ProviderAndWaitReplay(unittest.TestCase):
    digest=hashlib.sha256(f.png(0)).hexdigest()
    ok={"id":12,"mime":"image/png","size":99,"matches_expected":True}
    def simulate(self,replies,seconds=4):
        clock=MockClock()
        with patch.object(f,"time",clock),patch.object(f,"image_index",side_effect=replies) as idx:
            f.await_gallery_index(self.digest,seconds)
        return [c.args[0] for c in idx.call_args_list]
    def test_late_index_then_exact_bytes(self):
        self.assertEqual(self.simulate([[],[],[self.ok]]),[self.digest]*3)
    def test_stale_previous_generation_never_satisfies(self):
        stale=dict(self.ok,matches_expected=False)
        self.assertEqual(self.simulate([[stale],[],[self.ok]]),[self.digest]*3)
    def test_duplicate_or_wrong_mime_fail_closed(self):
        for rows in [[self.ok,self.ok],[dict(self.ok,mime="text/plain")]]:
            with self.assertRaises(ValueError): self.simulate([rows])
    def test_provider_malformed_or_transport_failure_is_fatal(self):
        for ex in [ValueError("unrecognized"),OSError("offline")]:
            with self.assertRaises(type(ex)): self.simulate([ex])
    def test_timeout_is_bounded_and_not_positive(self):
        with self.assertRaisesRegex(RuntimeError,"query-timeout"):
            self.simulate([TimeoutExpired("adb",.5)]*12,seconds=2)
    def test_late_provider_receipt_is_not_accepted(self):
        clock=MockClock()
        def late(expected,call): clock.now+=3;return [self.ok]
        with patch.object(f,"time",clock),patch.object(f,"image_index",side_effect=late):
            with self.assertRaises(RuntimeError): f.await_gallery_index(self.digest,2)
    def test_stage_hash_reference_and_order(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp); f.create(root/"png"); path=root/"png"/"live.png"
            dig=hashlib.sha256(path.read_bytes()).hexdigest(); calls=[]
            def sh(*args):
                calls.append(args[0]);return dig+"  witness.png" if args[0]=="sha256sum" else ""
            with patch.object(f,"adb",side_effect=lambda *a:calls.append(a[0])),patch.object(f,"sh",side_effect=sh),patch.object(f,"await_gallery_index",side_effect=lambda h:calls.append(h)):
                f.stage(path)
            self.assertEqual(calls,["push","sha256sum","am",dig])
    def test_inner_transient_budget_respects_one_outer_deadline(self):
        clock=MockClock();deads=[]
        node=next(ET.fromstring(XML).iter("node"))
        def tree(dead):
            deads.append(dead)
            if len(deads)==1:
                clock.now+=18
                raise f.FreshUIUnavailable("temporarily idle")
            return [node]
        with patch.object(f,"time",clock),patch.object(f,"tree",side_effect=tree):
            self.assertEqual(f.wait_nodes(f.thumbnail,30),[node])
        self.assertEqual(deads,[30,30])
    def test_expired_late_hierarchy_not_accepted(self):
        clock=MockClock(); node=next(ET.fromstring(XML).iter("node"))
        def tree(dead): clock.now=dead;return [node]
        with patch.object(f,"time",clock),patch.object(f,"tree",side_effect=tree):
            with self.assertRaisesRegex(RuntimeError,"expected UI control unavailable"):
                f.wait_nodes(f.thumbnail,30)
    def test_wrong_ui_ack_remains_fatal_not_transient(self):
        with patch.object(f,"tree",side_effect=RuntimeError("incorrect dump ack")) as get:
            with self.assertRaisesRegex(RuntimeError,"incorrect dump ack"):
                f.wait_nodes(f.thumbnail,30)
            self.assertEqual(get.call_count,1)
    def test_actual_scoped_uri_integrity_and_replacement_replay(self):
        hist,live=f.png(0),f.png(1)
        seq=iter([b"No result found.",("Row: 0 _id=18, _size=%d, mime_type=image/png"%len(hist)).encode(),hist,("Row: 0 _id=18, _size=%d, mime_type=image/png"%len(live)).encode(),live])
        cmds=[]
        def adb(args,**k):
            cmds.append(args)
            self.assertLessEqual(k["timeout"],8)
            return next(seq)
        clock=MockClock()
        with patch.object(f,"time",clock),patch.dict("os.environ",{"ANDROID_SERIAL":"emulator-5554"}),patch.object(f.subprocess,"check_output",side_effect=adb):
            f.await_gallery_index(hashlib.sha256(live).hexdigest(),8)
        self.assertEqual([c[5] for c in cmds], ["query","query","read","query","read"])
        self.assertTrue(all(c[-1]=="content://media/external/images/media/18" for c in cmds if c[5]=="read"))
        self.assertTrue(all(shlex.split(c[-1])==["relative_path='Pictures/TenRateStableWitness/' AND _display_name='witness.png'"] for c in cmds if c[5]=="query"))

if __name__=="__main__": unittest.main()
