"""Fixed v3.0.2.14 old-UI list actions; all coordinates derive from one fresh hierarchy."""
import re
import time

SAFE_MARKERS={
    "recent":("最近便签","Recent notes"), "new":("新建","New"), "trash":("回收站","Trash"),
    "past":("StableV5ArchiveSample",), "live":("StableV5LiveSample",),
    "done":("完成","Done"), "more":("更多","More"), "delete":("删除便签","Delete note"),
    "paper":("纸张与分类","Paper and categories"), "transcribe":("转写","Transcribe"),
    "versions":("恢复记录","Restore session"), "restore_point":("保存恢复点","Save restore point"),
    "back_notes":("回到便签","Back to notes"), "trash_header":("便签回收站","Note trash"),
    "move":("移入回收站","Move to trash"), "purge":("彻底删除","Delete permanently"),
    "confirm":("确认","Confirm"),
}

def box(n):
    m=re.fullmatch(r"\[(\d+),(\d+)\]\[(\d+),(\d+)\]", n.get("bounds",""))
    if m:
        l,t,r,b=map(int,m.groups())
        if l<r and t<b:return l,t,r,b

def active(n,pkg):
    return (n.get("package")==pkg and n.get("enabled")=="true" and
            n.get("visible-to-user","true")!="false" and box(n))

def matches(n,key):
    return any(n.get(k) in SAFE_MARKERS[key] for k in ("text","content-desc"))

def marker_ids(root,pkg):
    nodes=[n for n in root.iter("node") if active(n,pkg)]
    return sorted(k for k in SAFE_MARKERS if any(matches(n,k) for n in nodes))

def view_action(root,pkg,kind,previous):
    top=root.find("node")
    if top is None or top.get("package")!=pkg:return None
    target,anchors={
        "archive":("past",("recent","new","trash")),
        "menu":("delete",("paper","transcribe","versions","restore_point")),
    }[kind]
    candidates=[]
    for panel in top.iter("node"):
        region=active(panel,pkg)
        if not region or panel.get("scrollable")!="true":continue
        l,t,r,b=region
        if b-t<r-l:continue  # Exclude horizontal thumbnail / editor strips.
        desc=[n for n in panel.iter("node") if active(n,pkg)]
        if (sum(any(matches(n,k) for n in desc) for k in anchors)<2 and
                (previous!=region or not any(matches(n,target) for n in desc))):continue
        candidates.append((panel,region,desc))
    if len(candidates)>1:raise ValueError("ambiguous old fixture scroll region")
    if not candidates:
        # A list that fits entirely can expose no scrollable node. Permit only an
        # exact clickable target plus this screen's anchors; never swipe its window.
        nodes=[n for n in top.iter("node") if active(n,pkg)]
        region=active(top,pkg)
        if previous or not region or not any(matches(n,target) for n in nodes) or sum(
                any(matches(n,k) for n in nodes) for k in anchors)<2:return None
        candidates=[(top,region,nodes)]
    panel,region,nodes=candidates[0]
    if previous and region!=previous:raise ValueError("old fixture scroll region changed")
    parents={c:n for n in panel.iter() for c in n}
    points=set()
    for n in nodes:
        if not matches(n,target):continue
        x,y,u,v=box(n)
        px,py=(x+u)//2,(y+v)//2
        if not (region[0]<px<region[2] and region[1]<py<region[3]):continue
        while n is not panel:
            if active(n,pkg) and n.get("clickable")=="true":
                a,b,c,d=box(n)
                if a<=px<c and b<=py<d: points.add((px,py))
                break
            n=parents[n]
    if len(points)>1:raise ValueError("ambiguous actionable old fixture target")
    if points:return ("tap",points.pop(),region)
    if panel.get("scrollable")!="true":return None
    l,t,r,b=region
    return ("swipe",((l+r)//2,t+(b-t)*4//5,(l+r)//2,t+(b-t)//4,400),region)

def reveal(ui,kind):
    deadline=time.monotonic()+30
    previous=None
    swipes=0
    while time.monotonic()<deadline:
        try:action=view_action(ui.fresh_root(deadline),ui.PKG,kind,previous)
        except ui.FreshUIUnavailable:action=None
        if time.monotonic()>=deadline:break
        if action:
            name,args,region=action
            if name=="tap" or swipes<2:
                # Uncertain input acknowledgement is fatal; never repeat a tap.
                outcome=ui._ui_cmd(deadline,"shell","input",name,*map(str,args))
                if outcome.returncode or time.monotonic()>=deadline:
                    raise RuntimeError("old fixture input was not acknowledged in time")
                if name=="tap":return
                swipes+=1;previous=region
        time.sleep(min(.4,max(0,deadline-time.monotonic())))
    raise RuntimeError("exact actionable target unavailable in verified "+kind+" list")
