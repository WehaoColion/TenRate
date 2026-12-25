"""Recognize only the CI fixture's typed, synthetic Photo Picker tiles (Android 16)."""
import re
import struct

PACKAGES = frozenset(("com.android.photopicker", "com.google.android.photopicker"))
RGB = ((198, 39, 42), (28, 82, 174))
FOUND = ("thumbnail-found", "color-thumbnail-found")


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
        raise ValueError("unsupported picker frame")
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
        if all(bytes(buf[off:off+3]) == rgb for j in (2, 3, 5, 7, 8) for i in (2, 3, 5, 7, 8)
               for off in [4*((b+dy*j//10)*w+a+dx*i//10)]):
            matches[(a,b,c,d)] = n
    return list(matches.values())
