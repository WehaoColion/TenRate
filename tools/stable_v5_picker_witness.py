"""Recognize only the CI fixture's typed, synthetic Photo Picker tiles (Android 16)."""
import hashlib
import re
import struct

PACKAGES = frozenset(("com.android.photopicker", "com.google.android.photopicker"))
RGB = ((198, 39, 42), (28, 82, 174))
FOUND = ("thumbnail-found", "color-thumbnail-found")
# API 36 Google Photo Picker in the clean, pinned Pixel 6 image. The
# thumbnails are rendered darker than the source files. Two isolated
# fixtures (52971304367, 52970432719) recorded the 25-sample digests.
# Keep raw RGB matching everywhere. This second exact representation
# still requires a single eligible cell, focus and the exact source URI bytes.
GOOGLE_36_THUMBNAIL = (
    "5018d0006405375646c667e52dd9918a26f27bb6f91d9d4dae0082c29e0ded29",
    "95885ee3fa6255b56a41a02a2c892bc99c9c3213d4f3b559d7aab8c4af3129d2",
)


# Some Android 16 images still ship the MediaProvider view-based picker.
# Unlike an in-place 35 update, the two known generations have separate IDs.
TAGGED_PROVIDER = "com.google.android.providers.media.module"

def live_pair(nodes, raw):
    """Return the current picture only for one disjoint old/live pair in the isolated fixture."""
    p=TAGGED_PROVIDER
    if len(nodes)!=2: return None
    w,h,buf=frame(raw)
    cells={}
    boxes=[]
    for n in nodes:
        if n.get("package")!=p or n.get("class")!="android.widget.ImageView" or n.get("resource-id")!=p+":id/icon_thumbnail" or n.get("enabled")!="true":
            return None
        bounds=re.fullmatch(r"\[(\d+),(\d+)\]\[(\d+),(\d+)\]",n.get("bounds",""))
        if not bounds: return None
        a,b,c,d=map(int,bounds.groups())
        dx,dy=c-a,d-b
        if not (0<=a<c<=w and 0<=b<d<=h and 32<=dx<=w*.60 and dy>=32 and .75<=dx/dy<=1.35):
            return None
        if any(max(a,x0)<min(c,x1) and max(b,y0)<min(d,y1) for x0,y0,x1,y1 in boxes):
            return None
        boxes.append((a,b,c,d))
        samples=b"".join(bytes(buf[off:off+3]) for j in range(3,8) for i in range(3,8)
                         for off in [4*((b+dy*j//10)*w+a+dx*i//10)])
        matches=[i for i,color in enumerate(RGB) if samples==bytes(color)*25 or
            ((w,h)==(1080,2400) and dx>=w*.20 and hashlib.sha256(samples).hexdigest()==GOOGLE_36_THUMBNAIL[i])]
        if len(matches)!=1 or matches[0] in cells: return None
        cells[matches[0]]=n
    return cells[1] if set(cells)=={0,1} else None

def package(nodes):
    # Both tabs must belong to the same provider. Do not run against DocumentsUI
    # or an overlay using the same tab names.
    tabs = {}
    for n in nodes:
        p = n.get("package")
        if p not in PACKAGES:
            continue
        for value in (n.get("text"), n.get("content-desc")):
            if value in ("Photos", "照片"):
                tabs.setdefault(p, set()).add("photos")
            if value in ("Albums", "相册"):
                tabs.setdefault(p, set()).add("albums")
    return next(iter(tabs)) if len(tabs) == 1 and next(iter(tabs.values())) == {"photos", "albums"} else None


def in_focus(dump, p):
    focus = re.findall(rb"^\s*mCurrentFocus=Window\{[^}\r\n]*?\su0\s+([\w.]+)/", dump, re.M)
    return focus == [p.encode("ascii")]


def frame(raw):
    # AOSP screencap without -p: width, height, format, [dataspace], then tightly
    # packed native pixels. Refuse to infer color channels or stride.
    if len(raw) < 12:
        raise ValueError("short picker screen")
    w, h, fmt = struct.unpack_from("<III", raw)
    head = len(raw) - w * h * 4
    if not (32 <= w <= 4096 and 32 <= h <= 4096 and w*h <= 6000000 and fmt in (1, 2) and head in (12, 16)):
        # No screenshot data leaves this synthetic guest. A shortened transport
        # is distinct from a complete buffer with an unsupported channel layout.
        shape = f"{w}x{h} fmt={fmt}" if 32<=w<=4096 and 32<=h<=4096 and fmt<256 else "unrecognized"
        raise ValueError(f"unsupported picker frame: bytes={len(raw)} shape={shape}")
    return w, h, memoryview(raw)[head:]


def color_tiles(nodes, raw, p, idx):
    """Untagged Compose grid cells, never arbitrary buttons/labels or a fixed coordinate."""
    if p not in PACKAGES or package(nodes) != p:
        return []
    w,h,buf = frame(raw)
    rgb = bytes(RGB[idx])
    matches = {}
    for n in nodes:
        if (n.get("package") != p or n.get("class") != "android.view.View" or
            n.get("enabled") != "true" or n.get("clickable") != "true" or n.get("resource-id")):
            continue
        m = re.fullmatch(r"\[(\d+),(\d+)\]\[(\d+),(\d+)\]", n.get("bounds", ""))
        if not m: continue
        a,b,c,d = map(int, m.groups())
        dx,dy = c-a,d-b
        if not (0<=a<c<=w and 0<=b<d<=h and 32<=dx<=w*.60 and dy>=32 and .75<=dx/dy<=1.35):
            continue
        # Central 60% sampled at 25 separated points; checker overlays and
        # clipped cells cannot turn a missing witness into an arbitrary tap.
        samples = b"".join(bytes(buf[off:off+3]) for j in (2, 3, 5, 7, 8) for i in (2, 3, 5, 7, 8)
                           for off in [4*((b+dy*j//10)*w+a+dx*i//10)])
        if (samples == rgb*25 or
            (p=="com.google.android.photopicker" and (w,h)==(1080,2400) and dx>=w*.20
             and hashlib.sha256(samples).hexdigest()==GOOGLE_36_THUMBNAIL[idx])):
            matches[(a,b,c,d)] = n
    return list(matches.values())


def diagnostic_counts(nodes, raw, p, idx):
    """Publish only bounded count evidence; never screenshot pixels, text, or coordinates.

    Distinguishes a missing on-screen witness from a badly shaped accessibility
    tree or slightly color-transformed thumbnails. Never used for selection.
    """
    if p not in PACKAGES or package(nodes) != p:
        return {}
    w, h, pixels = frame(raw)
    expected = RGB[idx]

    def matches(x, y):
        off = 4 * (y * w + x)
        rgb = pixels[off:off + 3]
        return tuple(rgb) == expected, max(abs(a-b) for a,b in zip(rgb,expected)) <= 12

    # The fixed 8px observation lattice is bounded by frame() and contains only
    # aggregate match counts. It cannot recover the screenshot or any labels.
    grid_exact = grid_near = grid_red = grid_blue = grid_alternate = 0
    for y in range(4, h, 8):
        for x in range(4, w, 8):
            exact, near = matches(x,y)
            grid_exact += exact
            grid_near += near
            off=4*(y*w+x)
            red,green,blue=pixels[off:off+3]
            grid_red+=int(red>2*max(green,blue) and red>60)
            grid_blue+=int(blue>1.6*max(red,green) and blue>60)
            grid_alternate+=int((red,green,blue)==RGB[1-idx])

    square = set()
    exact_max = near_max = 0
    for n in nodes:
        if (n.get("package") != p or n.get("class") != "android.view.View" or
                n.get("enabled") != "true" or n.get("clickable") != "true" or n.get("resource-id")):
            continue
        m = re.fullmatch(r"\[(\d+),(\d+)\]\[(\d+),(\d+)\]", n.get("bounds", ""))
        if not m:
            continue
        a,b,c,d = map(int,m.groups())
        dx,dy = c-a,d-b
        if not (0<=a<c<=w and 0<=b<d<=h and 32<=dx<=w*.60 and dy>=32 and .75<=dx/dy<=1.35):
            continue
        square.add((a,b,c,d))
    for a,b,c,d in square:
        dx,dy=c-a,d-b
        counts=[matches(a+dx*i//10,b+dy*j//10) for j in (2,3,5,7,8) for i in (2,3,5,7,8)]
        exact_max=max(exact_max,sum(x for x,_ in counts))
        near_max=max(near_max,sum(x for _,x in counts))
    return {"untagged_eligible_cells":len(square), "grid_exact_matches":grid_exact,
            "large_cells":sum(1 for a,b,c,d in square if c-a>=w*.2),
            "red_dominant":grid_red, "blue_dominant":grid_blue, "alternate":grid_alternate,
            "grid_near_matches":grid_near, "cell_exact_max_of_25":exact_max,
            "cell_near_max_of_25":near_max}
