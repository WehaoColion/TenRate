"""Strict, read-only MediaStore receipt for the disposable stable-v5 gallery fixture."""
import hashlib
import re
import shlex


def image_index(expected, binary_adb, *, live=False):
    # The WHERE expression is one *remote shell* argument. Never enumerate other media.
    # API 36 caches thumbnails by MediaStore ID, including on an in-place
    # replacement of an equal-size file. Never query a collection or prefix.
    name="current-witness.png" if live else "witness.png"
    col=f"relative_path='Pictures/TenRateStableWitness/' AND _display_name='{name}'"
    reply=binary_adb("shell","content","query","--user","0","--uri",
        "content://media/external/images/media","--projection","_id:_size:mime_type",
        "--where",shlex.quote(col)).decode(errors="strict").strip()
    rows=[]
    if reply not in ("No result found.", "No result found"):
        for line in reply.splitlines():
            m=re.fullmatch(r"Row:\s*\d+\s+_id=(\d+),\s*_size=(\d+),\s*mime_type=([\w.+/-]+)",line.strip())
            if m is None: raise ValueError("unexpected MediaStore result (not a zero-row observation)")
            oid,size,mime=m.groups()
            if int(size)>8192: raise ValueError("unexpected synthetic image size")
            rows.append({"id":int(oid),"size":int(size),"mime":mime})
        if not rows: raise ValueError("empty response without zero-row receipt")
    # Read the MediaStore URI bytes (not just the local file on the shell path).
    if len(rows)==1:
        r=rows[0]
        data=binary_adb("exec-out","content","read","--user","0","--uri",
                        "content://media/external/images/media/"+str(r["id"]))
        r["sha256"]=hashlib.sha256(data).hexdigest()
        r["matches_expected"]=(len(data)==r["size"] and r["sha256"]==expected)
    return rows
