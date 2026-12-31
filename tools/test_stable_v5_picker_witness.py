"""Host replay of the original signed APK seed driver; no emulator-gate credit."""
import hashlib
import struct
import unittest
from unittest.mock import Mock, patch
from xml.etree.ElementTree import Element

import android_stable_v5_ui_fixture as ui
import stable_v5_picker_witness as w

P="com.google.android.photopicker"
BOX=(10,50,70,110)
W=144
H=160


def node(label="",box=BOX,p=P,**kw):
    a,b,c,d=box
    attrs={"package":p,"class":"android.view.View","bounds":f"[{a},{b}][{c},{d}]",
           "resource-id":"","content-desc":"","text":label,"enabled":"true","clickable":"true"}
    return Element("node",dict(attrs,**kw))


def screen(*tiles, fmt=1, header=16):
    buf=bytearray(W*H*4)
    for box,idx in tiles:
        a,b,c,d=box
        for y in range(b,d):
            buf[(y*W+a)*4:(y*W+c)*4]=bytes((*w.RGB[idx],255))*(c-a)
    return struct.pack("<III",W,H,fmt)+bytes(header-12)+buf


def tabs(p=P):
    return [node("Photos",(0,0,60,22),p),node("Albums",(65,0,138,22),p)]


class Clock:
    def __init__(self):self.t=0
    def monotonic(self):return self.t
    def sleep(self,n):self.t+=max(n,.001)


class PickerWitnessTests(unittest.TestCase):
    def test_36_current_is_the_unique_matching_photo_never_the_first_index(self):
        other=(75,50,135,110)
        p=w.TAGGED_PROVIDER
        def picture(rect):
            return node(box=rect,p=p,**{"resource-id":p+":id/icon_thumbnail","class":"android.widget.ImageView"})
        a,b=picture(BOX),picture(other)
        for nodes in [[a,b],[b,a]]:
            self.assertIs(w.live_pair(nodes,screen((BOX,0),(other,1))),b)
            self.assertIs(w.live_pair(nodes,screen((BOX,1),(other,0))),a)
            self.assertIsNone(w.live_pair(nodes,screen((BOX,1),(other,1))))
            self.assertIsNone(w.live_pair(nodes,screen((BOX,0))))
        for invalid in [[b],[a,b,a],[a,a],[a,node(box=other)]]:
            self.assertIsNone(w.live_pair(invalid,screen((BOX,0),(other,1))))

    def test_raw_formats_and_real_color_generation_independent(self):
        self.assertEqual(w.RGB,((198,39,42),(28,82,174)))
        import zlib
        for idx in (0,1):
            file=ui.png(idx)
            self.assertIn(bytes(w.RGB[idx])*32,zlib.decompress(file.split(b"IDAT",1)[1]))
            for head in (12,16):
                for fmt in (1,2):
                    tile=node()
                    self.assertEqual(w.color_tiles(tabs()+[tile],screen((BOX,idx),fmt=fmt,header=head),P,idx),[tile])
    def test_failure_diagnostics_distinguish_visibility_from_node_shape_without_selecting(self):
        active=tabs()+[node()]
        exact=w.diagnostic_counts(active,screen((BOX,0)),P,0)
        self.assertEqual(exact["cell_exact_max_of_25"],25)
        self.assertEqual(exact["untagged_eligible_cells"],1)
        self.assertGreater(exact["grid_exact_matches"],0)
        # A visible image lacking an eligible accessibility node cannot be selected.
        missing=tabs()+[node(clickable="false")]
        report=w.diagnostic_counts(missing,screen((BOX,0)),P,0)
        self.assertEqual(report["untagged_eligible_cells"],0)
        self.assertGreater(report["grid_exact_matches"],0)
        self.assertEqual(w.color_tiles(missing,screen((BOX,0)),P,0),[])
        # Approximate colors are diagnostic only; exact selection still refuses them.
        near=bytearray(screen((BOX,0)))
        for y in range(BOX[1],BOX[3]):
            for x in range(BOX[0],BOX[2]):
                near[16+4*(y*W+x)]+=5
        report=w.diagnostic_counts(active,near,P,0)
        self.assertEqual(report["cell_exact_max_of_25"],0)
        self.assertEqual(report["cell_near_max_of_25"],25)
        self.assertEqual(w.color_tiles(active,near,P,0),[])
        self.assertEqual(w.diagnostic_counts(tabs("com.other"),near,P,0),{})

    def test_displayed_wrong_generation_absent_or_multiple_never_single(self):
        tile=node(); other=(75,50,135,110); nodes=tabs()+[tile,node(box=other)]
        self.assertEqual(w.color_tiles(nodes,screen((BOX,0)),P,1),[])
        self.assertEqual(w.color_tiles(nodes,screen(),P,0),[])
        self.assertEqual(len(w.color_tiles(nodes,screen((BOX,0),(other,0)),P,0)),2)
    def test_no_fixed_point_wrong_layout_or_overlay_selection(self):
        img=screen((BOX,0))
        for ns in [tabs("com.other")+[node()],tabs()+[node(p="com.other")],[node(),tabs()[0]],
                   tabs()+[node(clickable="false")],tabs()+[node(enabled="false")],
                   tabs()+[node(**{"resource-id":"p:id/arbitrary"})],tabs()+[node(box=(0,0,288,400))],
                   tabs()+[node(**{"class":"android.widget.Button"})]]:
            self.assertEqual(w.color_tiles(ns,img,P,0),[])
        self.assertFalse(w.in_focus(b"mFocusedApp=ActivityRecord{0 u0 "+P.encode()+b"/.Activity}",P))
        self.assertFalse(w.in_focus(b"mCurrentFocus=Window{84 u0 com.other/.Activity}",P))
    def test_single_bad_pixel_or_unsupported_screencap_fails_closed(self):
        img=bytearray(screen((BOX,0)))
        off=16+4*((50+30)*W+10+30);img[off]=0
        self.assertEqual(w.color_tiles(tabs()+[node()],img,P,0),[])
        for bad in (img[:-7],img[:9],screen((BOX,0),fmt=4),screen((BOX,1),header=24)):
            with self.assertRaises(ValueError):w.frame(bad)
    def replay(self,phase,ns,images,api=b"36",match=True,focused=True,late=False):
        idx=int(phase==ui.LIVE);clock=Clock();tile_iters=iter(images);calls=[]
        rows=Mock(return_value=[{"mime":"image/png","matches_expected":match}])
        def cmd(dead,*a):
            calls.append(a);self.assertGreater(dead,clock.t)
            if a[:2]==("shell","getprop"): data=api
            elif a[:2]==("shell","dumpsys"): data=b"  mCurrentFocus=Window{84 u0 "+(P if focused else "other.app").encode()+b"/.Main}"
            elif a==("exec-out","screencap"):data=next(tile_iters,screen())
            else:self.fail(str(a))
            return Mock(returncode=0,stdout=data)
        if late:
            def read(*args,live=False):
                self.assertEqual(live,idx==1)
                clock.t=100
                return [{"mime":"image/png","matches_expected":True}]
            rows.side_effect=read
        with patch.object(ui,"tree",return_value=ns),patch.object(ui,"time",clock),patch.object(ui,"_ui_cmd",side_effect=cmd),patch.object(ui,"image_index",rows):
            self.rows,self.calls,self.clock=rows,calls,clock
            result=ui.wait_photo(phase,1.5)
        if result[1]=="color-thumbnail-found":self.assertEqual(rows.call_args.args[0],hashlib.sha256(ui.png(idx)).hexdigest())
        return result
    def test_picker_shading_still_requires_the_exact_current_generation(self):
        width,height=1080,2400
        box=(60,800,420,1160)
        tile=node(box=box)
        for idx,shade in enumerate(((158,31,34),(22,65,138))):
            frame=bytearray(struct.pack("<IIII",width,height,1,0)+bytes(width*height*4))
            for y in range(box[1],box[3]):
                at=16+4*(y*width+box[0])
                frame[at:at+360*4]=bytes((*shade,255))*360
            self.assertEqual(w.color_tiles(tabs()+[tile],frame,P,idx),[tile])
            self.assertEqual(w.color_tiles(tabs()+[tile],frame,P,1-idx),[])
            frame[16+4*(980*width+240)]^=1
            self.assertEqual(w.color_tiles(tabs()+[tile],frame,P,idx),[])

    def test_both_generations_with_exact_uri_and_focus(self):
        for i,phase in enumerate((ui.PAST,ui.LIVE)):
            tile=node()
            self.assertEqual(self.replay(phase,tabs()+[tile],[screen((BOX,1-i)),screen((BOX,i))]),(tile,"color-thumbnail-found"))
            self.assertEqual(self.calls.count(("exec-out","screencap")),2)
            self.assertEqual(self.rows.call_args.kwargs,{"live":bool(i)})
    def test_no_tap_for_mismatched_scoped_bytes_frame_after_deadline_or_wrong_focus(self):
        for opt in (dict(match=False),dict(late=True),dict(focused=False),dict(api=b"35")):
            with self.assertRaisesRegex(RuntimeError,"witness unavailable"):
                self.replay(ui.PAST,tabs()+[node()],[screen((BOX,0))]*5,**opt)
            if opt in (dict(focused=False),dict(api=b"35")):
                self.assertNotIn(("exec-out","screencap"),self.calls)
                self.rows.assert_not_called()
    def test_exact_35_path_still_preferred_duplicate_visual_rejected(self):
        tile=node(**{"resource-id":"p:id/icon_thumbnail"})
        self.assertEqual(self.replay(ui.LIVE,[tile],[],api=b"35"),(tile,"thumbnail-found"))
        self.assertFalse(self.calls)
        other=(75,50,135,110)
        with self.assertRaisesRegex(ValueError,"ambiguous"):
            self.replay(ui.LIVE,tabs()+[node(),node(box=other)],[screen((BOX,1),(other,1))])
        self.rows.assert_not_called()
    def test_empty_display_reopens_only_through_same_signed_editor_within_one_deadline(self):
        clk=Clock();tile=node();picker=tabs()+[tile];editor=[node(ui.PAST,p=ui.PKG,**{"class":"android.widget.EditText"}),node("图片",p=ui.PKG)]
        xml=iter([picker,picker,[node(ui.LIVE,p=ui.PKG)]+editor[1:],editor,picker])
        shots=iter([screen(),screen(),screen((BOX,0))]);commands=[];deadlines=[]
        def run(dead,*args):
            deadlines.append(dead)
            if args[:2]==("shell","getprop"):out=b"36"
            elif args[:2]==("shell","dumpsys"):out=b"mCurrentFocus=Window{abc u0 "+P.encode()+b"/.Main}"
            elif args[:2]==("exec-out","screencap"):out=next(shots)
            elif args[:2]==("shell","input"):commands.append((tuple(args[2:]),clk.t));out=b""
            else:self.fail(str(args))
            return Mock(returncode=0,stdout=out)
        with patch.object(ui,"tree",side_effect=lambda dead:next(xml)),patch.object(ui,"time",clk),patch.object(ui,"_ui_cmd",side_effect=run),patch.object(ui,"image_index",return_value=[{"mime":"image/png","matches_expected":True}]):
            self.assertEqual(ui.wait_photo(ui.PAST,5),(tile,"color-thumbnail-found"))
        self.assertEqual([k for k,t in commands],[("keyevent","KEYCODE_BACK"),("tap","40","80")]);self.assertGreater(commands[1][1]-commands[0][1],.6)
        self.assertEqual(set(deadlines),{5})
    def test_real_choose_wires_actual_tap_and_confirmation_only_after_evidence(self):
        pic=node(); done=node("Add (1)",box=(85,125,140,154)); obs=Mock()
        def confirm(pred):
            self.assertTrue(pred(done));self.assertFalse(pred(node("Add (2)")));return [done]
        with patch.object(ui,"hit"),patch.object(ui,"wait_photo",return_value=(pic,"color-thumbnail-found")),patch.object(ui,"wait_nodes",side_effect=confirm),patch.object(ui,"tap") as tap:
            ui.choose(ui.LIVE,obs)
        self.assertEqual([c.args[0] for c in tap.call_args_list],[pic,done]);obs.assert_called_once_with(ui.LIVE,"color-thumbnail-found")
        with patch.object(ui,"hit"),patch.object(ui,"wait_photo",side_effect=RuntimeError("not visible")),patch.object(ui,"tap") as tap:
            with self.assertRaisesRegex(RuntimeError,"not visible"):ui.choose(ui.LIVE,obs)
            tap.assert_not_called()
        obs.assert_called_with(ui.LIVE,"thumbnail-failure")
