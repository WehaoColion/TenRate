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
        with patch.object(f,"hit"),patch.object(f,"wait_nodes",return_value=[1,2]),patch.object(f,"tap") as t:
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

if __name__=="__main__": unittest.main()
