// 3.0.3.149 - Compare uniform input bursts on both real editors.
// Signed-APK acceptance. The same tall field remains composed and focused while the
// reader pans. A semantic EditText can report its entire text even when the caret
// is off screen: use recognizable glyphs from the actual rendered line as well.
use super::{adb, add_page, attr, clear_overlay, command, edit_fields, evidence, key, knowledge,
            nodes, tap, tap_label, tree, write_text, ACTIVITY, APP};
use super::android_knowledge_share_probe::ime_shown;
use super::android_save_probe_fixture::SqliteWriter;
use std::{fs, path::Path, process::Command, thread::sleep, time::{Duration, Instant}};

type Check<T> = Result<T, String>;
type Rect = [i32; 4];

#[path = "android_input_burst.rs"]
mod android_input_burst;
pub(super) use android_input_burst::{audit, measure as burst, navigation};

fn words() -> String {
    // Distinct lines even at different densities/font sizes. Short numeric words
    // avoid IME spelling fixes and leave space so ordinary same-line edits fit.
    (0..240u64).map(|n| format!("{:07}", (n * 994_367 + 8_314_719) % 10_000_000))
        .collect::<Vec<_>>().join(" ")
}
fn ensure_ime() -> Check<()> {
    ime_shown()?.then_some(()).ok_or_else(|| "Software IME is not visibly shown".into())
}
fn owned_edit(xml: &str, prefix: &str) -> Check<(String, Rect)> {
    let mut found = xml.split("<node ").skip(1).filter_map(|part| {
        let head = part.split_once('>')?.0;
        if attr(head, "package") != APP || attr(head, "class") != "android.widget.EditText"
            || attr(head, "focused") != "true" || attr(head, "enabled") != "true" { return None; }
        let value = attr(head, "text");
        if !value.starts_with(prefix) { return None; }
        let bounds = nodes(&format!("<node {head}>")).pop()?.bounds;
        (bounds[2] > bounds[0] && bounds[3] > bounds[1]).then_some((value, bounds))
    });
    let result = found.next().ok_or("No visible, focused, app-owned fixture field")?;
    if found.next().is_some() { return Err("Ambiguous fixture field".into()); }
    Ok(result)
}
fn durable(title: &str, body: &str) -> Check<()> {
    // Only the exact synthetic field in this fresh test guest. No writes/repairs.
    let hex = body.as_bytes().iter().map(|b| format!("{b:02X}")).collect::<String>();
    let query = format!("SELECT count(*) FROM current_snapshot s, json_each(s.app_data_json,'$.notes') n, json_each(n.value,'$.document.blocks') b WHERE s.workspace_key='guest' AND json_extract(n.value,'$.title')='{title}' AND hex(json_extract(b.value,'$.text'))='{hex}';");
    let sql = format!("sqlite3 -readonly -batch -cmd '.timeout 2000' {} \"{query}\"", super::android_save_probe_fixture::DATABASE);
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(15) {
        match command(&["shell", &sql])?.trim() {
            "1" if start.elapsed() < Duration::from_secs(15) => return Ok(()),
            "0" => sleep(Duration::from_millis(150)),
            other => return Err(format!("Unexpected exact local row count: {other}")),
        }
    }
    Err("Exact long field did not reach disk".into())
}
fn field(root: &Path, label: &str, prefix: &str) -> Check<(String, Rect)> {
    let xml = tree()?;
    fs::write(root.join(format!("{label}.xml")), &xml).map_err(|e| e.to_string())?;
    owned_edit(&xml, prefix)
}
fn gesture(x: i32, from: i32, to: i32) -> Check<()> {
    command(&["shell","input","swipe",&x.to_string(),&from.to_string(),&x.to_string(),&to.to_string(),"730"])?;
    Ok(())
}
fn click(x: i32, y: i32) -> Check<()> {
    command(&["shell","input","tap",&x.to_string(),&y.to_string()])?;
    Ok(())
}

struct Image { w: i32, h: i32, gray: Vec<u8> }
impl Image {
    fn pixel(&self, x: i32, y: i32) -> u8 { self.gray[(y*self.w+x) as usize] }
    fn edge(&self, x:i32, y:i32) -> i8 {
        let diff = i16::from(self.pixel(x+1,y)) - i16::from(self.pixel(x-1,y));
        if diff > 60 {1} else if diff < -60 {-1} else {0}
    }
    fn valid(&self, [l,t,r,b]: Rect) -> bool { l>=2 && l<r && r<self.w-2 && t>=0 && t<b && b<=self.h }
}
fn shot(root: &Path, label: &str) -> Check<Image> {
    let png = adb(&["exec-out","screencap","-p"])?;
    if !png.status.success() || !png.stdout.starts_with(b"\x89PNG\r\n\x1a\n") ||
        !png.stdout.ends_with(b"IEND\xaeB\x60\x82") { return Err(format!("{label}: incomplete capture")); }
    let path = root.join(format!("{label}.png"));
    fs::write(&path, png.stdout).map_err(|e| e.to_string())?;
    let out = Command::new("convert").arg(&path).args(["-colorspace","Gray","-depth","8","pgm:-"])
        .output().map_err(|e| e.to_string())?;
    let data = &out.stdout;
    let mut head = data.splitn(4, |b| *b == b'\n');
    if !out.status.success() || head.next()!=Some(b"P5") {return Err("Invalid screenshot pixel data".into());}
    let dims: Vec<i32> = std::str::from_utf8(head.next().unwrap_or_default()).unwrap_or_default()
        .split_whitespace().filter_map(|n| n.parse().ok()).collect();
    if dims.len()!=2 || head.next()!=Some(b"255") {return Err("Invalid pixel dimensions/depth".into());}
    let (w,h)=(dims[0],dims[1]);
    let gray = head.next().unwrap_or_default().to_vec();
    if !(1..=8192).contains(&w) || !(1..=8192).contains(&h) || gray.len()!=(w*h) as usize {
        return Err("Invalid screenshot byte count".into());
    }
    Ok(Image{w,h,gray})
}

struct Line { y:i32, points:Vec<(i32,i32,i8)> }
impl Line {
    fn score(&self, image:&Image, dy:i32) -> usize {
        self.points.iter().filter(|&&(x,y,v)| {
            let y=y+dy;
            y>=0 && y<image.h && x>=2 && x<image.w-2 && image.edge(x,y)==v
        }).count()*100/self.points.len()
    }
}
// Fingerprint unique ink, not blank paper, fixed chrome, a caret, horizontal rules or the keyboard.
fn lines(img:&Image, area:Rect) -> Check<Vec<Line>> {
    if !img.valid(area) { return Err(format!("Invalid text crop {area:?}")); }
    let [left,top,right,bottom]=area;
    let mut groups:Vec<(i32,i32)>=Vec::new();
    for y in top..bottom {
        if (left..right).step_by(2).filter(|&x|img.edge(x,y)!=0).take(10).count()<10 {continue;}
        if let Some(last)=groups.last_mut() {if y-last.1<=3 {last.1=y; continue;}}
        groups.push((y,y));
    }
    let mut result=Vec::new();
    for (begin,end) in groups {
        if end-begin<6 || begin<=top+2 || end>=bottom-3 {continue;}
        let mut points=Vec::new();
        for y in (begin..=end).step_by(2) {for x in (left..right).step_by(3) {
            let e=img.edge(x,y); if e!=0 {points.push((x,y,e));}
        }}
        if points.len()>=48 {result.push(Line{y:(begin+end)/2,points});}
    }
    Ok(result)
}
fn stable(refs:&[Line], img:&Image) -> Check<()> {
    if refs.len()<2 {return Err("Fewer than two independent authored lines visible".into());}
    for line in refs {
        let best=(-2..=2).map(|dy|line.score(img,dy)).max().unwrap_or(0);
        if best<90 {return Err(format!("Unrequested viewport shift or loss of text at y={}: {best}% ink match within 2 px",line.y));}
    }
    Ok(())
}
fn occurrences(line:&Line, img:&Image, top:i32, bottom:i32)->Vec<i32>{
    let mut hits=Vec::new();
    let lo=line.points.iter().map(|&(_,y,_)|y-line.y).min().unwrap();
    let hi=line.points.iter().map(|&(_,y,_)|y-line.y).max().unwrap();
    for y in top-lo..bottom-hi {
        if line.score(img,y-line.y)>=90 && hits.last().is_none_or(|p|y-*p>3){hits.push(y);}
    }
    hits
}
fn sequence_interior(before:&str, after:&str, seq:&str)->Option<usize>{
    if !before.is_ascii() || !after.is_ascii() || after.len()!=before.len()+seq.len() {return None;}
    after.match_indices(seq).map(|(i,_)|i).find(|&i| i>=before.len()/12 && i<=before.len()*11/12
        && after[..i]==before[..i] && after[i+seq.len()..]==before[i..])
}
fn inserted(before:&str, after:&str, digit:u8)->Check<usize>{
    if !before.is_ascii() || !after.is_ascii() || after.len()!=before.len()+1 {return Err("Fixture text length changed unexpectedly".into());}
    let offset=before.bytes().zip(after.bytes()).take_while(|(a,b)|a==b).count();
    let mut index=offset;
    if after.as_bytes()[index]!=digit && index>0 && after.as_bytes()[index-1]==digit { index-=1; }
    if after.as_bytes()[index]!=digit || before[..index]!=after[..index] || before[index..]!=after[index+1..] ||
        index < before.len()/12 || index > before.len()*11/12 {return Err(format!("Not a single insertion in the interior: {index}/{}",before.len()));}
    Ok(index)
}

fn start(root:&Path, is_knowledge:bool, title:&str)->Check<()>{
    command(&["shell","am","force-stop",APP])?;
    command(&["shell","am","start","-W","-n",ACTIVITY])?;
    if is_knowledge { knowledge(root)?; add_page(root)?; } else {
        let mut home=false;
        for _ in 0..9 {
            clear_overlay()?;
            let s=tree()?;
            if (s.contains("最近便签") || s.contains("Recent notes")) && (s.contains("回收站") || s.contains("Trash")) {
                home=true;break;
            }
            if !tap_label(&["便签","Sticky notes","Quick notes"])? {sleep(Duration::from_millis(600));}
        }
        if !home || !tap_label(&["新建","New"])? {return Err("Cannot create real sticky fixture".into());}
    }
    let fields=edit_fields()?;
    if fields.len()<2 {return Err("Missing real document title/body".into());}
    tap(&fields[0])?;
    // New fixture only; replace the localized default title, if present.
    command(&["shell","input","keycombination","KEYCODE_CTRL_LEFT","KEYCODE_A"])?;
    write_text(title)?;
    tap(&edit_fields()?.into_iter().last().ok_or("Missing body")?)?;
    if is_knowledge {
        write_text("76411836")?;
        key("66")?;
        if !tap_label(&["插入","Insert","＋"])? || !tap_label(&["一级标题","Heading 1","H1 标题"])? {
            return Err("Cannot create the real H1 in the block document".into());
        }
        tap(&edit_fields()?.into_iter().last().ok_or("Missing H1 field")?)?;
    }
    Ok(())
}

// input text gives the entire batch one timestamp. A busy virtual display
// can age out its last keys in InputDispatcher before they reach the app.
// Keep the same virtual keyboard, number of presses, order, and batch sizes.
// Android's keyevent command timestamps each down/up pair as it is sent.
// Never pause, replay a key, inject into SQLite or repair the resulting text.
fn send_fresh_keys(batch: &str) -> Check<()> {
    if batch.is_empty() || batch.len() > 96 { return Err("Unexpected key batch length".into()); }
    let mut args = String::from("input keyboard keyevent");
    for b in batch.bytes() {
        match b {
            b'0'..=b'9' => args.push_str(&format!(" KEYCODE_{}", b as char)),
            b' ' => args.push_str(" KEYCODE_SPACE"),
            _ => return Err("Only numeric fixture keys and literal spaces are allowed".into()),
        }
    }
    command(&["shell",&args])?;
    Ok(())
}

fn scenario(root:&Path, is_knowledge:bool)->Check<String>{
    let title=if is_knowledge {"8093710450"} else {"8093710451"};
    start(root,is_knowledge,title)?;
    let payload=words();
    let mut first=true;
    for group in payload.split(' ').collect::<Vec<_>>().chunks(12) {
        let text=format!("{}{}",if first {""}else{" "},group.join(" "));
        send_fresh_keys(&text)?;
        first=false;
    }
    let prefix=if is_knowledge {"# 8314719"}else{"8314719"};
    let expected=if is_knowledge {format!("# {payload}")}else{payload};
    let (initial,_)=field(root,"01_authored",prefix)?;
    if initial!=expected {
        let first=initial.bytes().zip(expected.bytes()).take_while(|(l,r)|l==r).count();
        return Err(format!("Full authored fixture differs in the actual editor: expected {} bytes, saw {}, first mismatch at {first}",expected.len(),initial.len()));
    }
    durable(title,&expected)?;
    // Establish an interior selection. Physical navigation should legitimately
    // reveal it; this is setup, never a recovery after measuring unwanted movement.
    evidence(root,"01_before_navigation");
    for _ in 0..16 {
        // USER navigation must reach a rendered selection before the next Up.
        // This setup is separate from all typing and timed measurements.
        key("KEYCODE_DPAD_UP")?;
    }
    evidence(root,"02_after_navigation");
    if std::env::args().nth(2).as_deref() != Some("--viewport") {
        // The full document journey also approaches the edit by touch. Do this
        // exactly once BEFORE sampling. No probing for a better result or retry.
        let (_, [l,t,r,b])=field(root,"02_before_initial_pan",prefix)?;
        let h=b-t;
        if h<320 || r-l<200 {return Err("No usable viewport for initial gesture".into());}
        gesture(l+(r-l)/2,t+h/4,t+3*h/4)?;
        sleep(Duration::from_millis(1100));
        evidence(root,"02_after_initial_pan");
    }
    ensure_ime()?;
    let (value,b)=field(root,"02_positioned",prefix)?;
    if value!=expected {return Err("Selection navigation changed text".into());}
    let [l,t,r,bt]=b; let width=r-l; let height=bt-t;
    if width<200 || height<320 {return Err(format!("Tall field does not fill a measurement viewport: {b:?}"));}
    let area=[l+width/20,t+height/14,l+width*48/100,bt-height/14];
    let before=shot(root,"03_before_tap")?;
    let refs=lines(&before,area)?;
    if refs.len()<5 {return Err(format!("Only {} visible authored rows",refs.len()));}
    let mid=refs.len()/2;
    let y=refs[mid].y;
    let x=l+width*68/100;
    if occurrences(&refs[mid],&before,area[1],area[3]).len()!=1 {return Err("Active glyph line is not unique in the visible text".into());}
    click(x,y)?;
    let focused=shot(root,"04_focus")?;
    stable(&refs[..=mid],&focused)?;
    // One same-line digit, always to the right of the captured glyph strips.
    command(&["shell","input","text","8"])?;
    let immediately=shot(root,"05_input")?;
    stable(&refs[..mid],&immediately)?;
    let (edited,_)=field(root,"06_edited",prefix)?;
    let offset=inserted(&expected,&edited,b'8')?;
    durable(title,&edited)?;
    // Capture after local persistence, then again beyond delayed caret requests.
    for (i,delay) in [0,150,700,1500].into_iter().enumerate(){
        sleep(Duration::from_millis(delay));
        let img=shot(root,&format!("07_idle_{i}"))?;
        stable(&refs[..=mid],&img)?;
    }
    ensure_ime()?;
    let (unchanged,_)=field(root,"08_before_pan",prefix)?;
    if unchanged!=edited {return Err("Focus/contents changed without input".into());}
    // Hold the actual SQLite writer, issue one fresh edit followed by a real drag
    // without any intermediate poll or wait, then release it. Its durable save
    // and any resulting model/layout notification now occur AFTER the user pan.
    let writer=SqliteWriter::acquire()?;
    let from=t+height/8; let to=bt-height/8;
    let result=command(&["shell",&format!("input text 6 && input swipe {x} {from} {x} {to} 730")]);
    let rollback=writer.release();
    result?; rollback?;
    let _=shot(root,"09_drag_release")?;
    let mut panned=None;
    for i in 0..4 {
        if i>0 {gesture(x,from,to)?;}
        // A genuine drag can legitimately fling briefly after finger-up. We
        // still require positive forward displacement, then a stationary held
        // viewport with the selected line actually gone (not old XML).
        sleep(Duration::from_millis(950));
        let img=shot(root,&format!("09_manual_{i}"))?;
        let hits=occurrences(&refs[mid],&img,t,bt);
        if hits.is_empty() {panned=Some(img);break;}
        if hits.len()!=1 || hits[0]<y+height/10 {return Err(format!("Manual pan did not move forward or snapped back: {y} -> {hits:?}"));}
    }
    let panned=panned.ok_or("Manual scroll did not move the selected line out of view")?;
    let pan_refs=lines(&panned,area)?;
    let (pan_edit,_)=field(root,"10_pan_focus",prefix)?;
    let pos=sequence_interior(&expected,&pan_edit,"86").ok_or("Exact in-flight edit lost focus, moved or changed unrelated text during pan")?;
    durable(title,&pan_edit)?;
    for (i,delay) in [0,200,700,1700].into_iter().enumerate(){
        sleep(Duration::from_millis(delay));
        let img=shot(root,&format!("10_manual_idle_{i}"))?;
        stable(&pan_refs,&img)?;
        if !occurrences(&refs[mid],&img,t,bt).is_empty() {return Err("Durable save snapped the viewport back to the caret".into());}
    }
    ensure_ime()?;
    let (same,_)=field(root,"11_pan_focus",prefix)?;
    if same!=pan_edit { return Err("Manual pan lost focus or altered the field".into()); }
    command(&["shell","input","text","9"])?;
    let (next,_)=field(root,"12_resume_edit",prefix)?;
    if sequence_interior(&expected,&next,"869")!=Some(pos) {return Err("Typing after pan failed to preserve the exact original caret position".into());}
    durable(title,&next)?;
    let returned=shot(root,"13_visible_caret_line")?;
    let hits=occurrences(&refs[mid],&returned,t,bt);
    if hits.len()!=1 {return Err(format!("Edited line was not uniquely visible on resuming input: {hits:?}"));}
    ensure_ime()?;
    Ok(format!("{}: {} synthetic bytes; edited at {}; {} independently sampled visible rows; manual pan displaced the caret line, and typing brought it back at y={}. Exact final field verified on disk.", if is_knowledge{"knowledge H1"}else{"sticky plain text"},expected.len(),offset,refs.len(),hits[0]))
}

pub(super) fn both(root:&Path)->Check<String>{
    let mut reports=Vec::new();let mut errors=Vec::new();
    for (name,knowledge) in [("knowledge",true),("sticky",false)]{
        let dir=root.join(format!("long_viewport_{name}"));
        fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
        match scenario(&dir,knowledge){
            Ok(report)=>reports.push(report),
            Err(error)=>{evidence(&dir,"failure");errors.push(format!("{name}: {error}"));}
        }
    }
    let summary=reports.join("\n");
    if errors.is_empty(){Ok(summary)}else{Err(format!("{summary}\n{}",errors.join("\n")))}
}

#[cfg(test)]
mod tests {
    use super::*;
    fn patterned(dy:i32,dy2:i32)->Image {
        let (w,h)=(300,300);
        let mut im=Image{w,h,gray:vec![245;(w*h) as usize]};
        for (k,offset) in (0..8).zip([dy,dy,dy,dy,dy2,dy2,dy2,dy2]){
            let y=23+k*30+offset;
            for yy in y..y+13 {
                for digit in 0..14 {
                    let x=12+digit*13+((digit*k+digit*digit)%9);
                    for xx in x..x+4 {im.gray[(yy*w+xx) as usize]=40;}
                }
            }
        }
        im
    }
    #[test] fn genuine_raster_shift_and_partial_shift_fail_while_single_pixel_noise_is_tolerated(){
        let base=patterned(0,0);
        let refs=lines(&base,[5,5,219,289]).unwrap();
        assert_eq!(refs.len(),8);
        stable(&refs,&base).unwrap();
        stable(&refs,&patterned(1,-1)).unwrap();
        assert!(stable(&refs,&patterned(6,6)).is_err());
        assert!(stable(&refs,&patterned(0,6)).is_err());
        assert_eq!(occurrences(&refs[3],&patterned(6,6),5,289).len(),1);
        assert!(occurrences(&refs[3],&patterned(6,6),5,65).is_empty());
        assert!(stable(&[],&base).is_err());
        let blank=Image{w:300,h:300,gray:vec![255;90000]};
        assert!(lines(&blank,[5,5,219,289]).unwrap().is_empty());
        assert!(stable(&refs,&blank).is_err());
    }
    #[test] fn exact_app_focused_field_required() {
        let n = format!(r#"<node package="{APP}" class="android.widget.EditText" text="8314719 original" focused="true" enabled="true" bounds="[0,1][50,60]"/>"#);
        assert_eq!(owned_edit(&n,"83147").unwrap().1,[0,1,50,60]);
        for bad in [n.replace(APP,"ime"), n.replace("EditText","TextView"), n.replace("true","false"), n.replace("[50,60]","[0,0]"), format!("{n}{n}")] {
            assert!(owned_edit(&bad,"83147").is_err());
        }
    }
    #[test] fn input_must_remain_in_real_document_interior(){
        let s="123456789012345678901234";
        let i=13;
        let e=[&s[..i],"8",&s[i..]].concat();
        assert_eq!(inserted(s,&e,b'8').unwrap(),i);
        let two=[&s[..i],"86",&s[i..]].concat();
        assert_eq!(sequence_interior(s,&two,"86"),Some(i));
        assert_eq!(sequence_interior(s,&two.replace("12","99"),"86"),None);
        assert_eq!(sequence_interior(s,&format!("{s}86"),"86"),None);
        for bad in [format!("{s}8"),format!("8{s}"),s.into(),s.replace("34","44"),e.replace("90","70")]{
            assert!(inserted(s,&bad,b'8').is_err());
        }
    }
}
