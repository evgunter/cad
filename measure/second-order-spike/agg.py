"""MEASUREMENT ONLY: per contact, per depth, the three κ_rel forms against K·ε."""
import math, re, sys
from collections import defaultdict

LINE = re.compile(r"TMPSPIKE test=(\S+) scalar=(\S+) faces=(\S+) at=(\S+) kind=(\S+) keps=(\S+) tier3=(\S+) depth=(\d+) src=(\S) pc=(\S+) mvf=(\S+) vx=(\S+) runcell=(\S+)")

def iv(s):
    lo, hi = (float(x) for x in s.split(","))
    return lo, hi

def mag_lo(i):
    lo, hi = i
    if not (math.isfinite(lo) and math.isfinite(hi)):
        return 0.0
    if lo > 0: return lo
    if hi < 0: return -hi
    return 0.0

rows = defaultdict(lambda: defaultdict(list))
meta = {}
for path in sys.argv[1:]:
    for line in open(path, errors="replace"):
        m = LINE.search(line)
        if not m: continue
        test, sc, faces, at, kind, keps, t3, d, src, pc, mvf, vx, rc = m.groups()
        key = (test, sc, faces, at)
        meta[key] = (kind, float(keps), None if t3 == "none" else float(t3), iv(vx))
        rows[key][int(d)].append((src, iv(pc), iv(mvf), float(rc)))

import os
CSV = open(os.environ["CSV"], "w") if os.environ.get("CSV") else None
if CSV: CSV.write("test,scalar,faces,at,kind,vxlo,vxhi,keps,t3,ball,walkmax,below,pc_dec,pc_t3,pc_cell_first,pc_cell_last,mvf_dec,mvf_t3,mvf_cell_first,mvf_cell_last,vx_t3,vx_cell_first,vx_cell_last,run_last,depth_last\n")
def p3v_(t3, kv, keps):
    return 0 if (t3 is not None and 0.5 * kv * t3 * t3 > keps) else None
def first(seq):
    return next((d for d in seq), None)

for key in sorted(rows):
    kind, keps, t3, vx = meta[key]
    kv = mag_lo(vx)
    ball = math.sqrt(2 * keps / kv) if kv > 0 else float("inf")
    per = rows[key]
    out = {}
    for d in sorted(per):
        cells = per[d]
        w = [c for c in cells if c[0] == "W"]
        use = w if w else cells
        src = "W" if w else "D"
        res = {"src": src, "n": len(use), "run": max(c[3] for c in use)}
        for name, idx in (("pc", 1), ("mvf", 2)):
            mags = [mag_lo(c[idx]) for c in use]
            res[name] = min(mags)
            res[name + "_t3"] = t3 is not None and all(0.5 * m * t3 * t3 > keps for m in mags)
            res[name + "_cell"] = all(0.5 * mag_lo(c[idx]) * c[3] ** 2 > keps for c in use)
        res["vx_cell"] = all(0.5 * kv * c[3] ** 2 > keps for c in use)
        out[d] = res
    ds = sorted(out)
    def fd(pred):
        return next((d for d in ds if pred(out[d])), None)
    def last(pred):
        good = [d for d in ds if pred(out[d])]
        return good[-1] if good else None
    walk_max = max((d for d in ds if out[d]["src"] == "W"), default=None)
    below = fd(lambda r: r["run"] < ball)
    if CSV is not None:
        CSV.write(",".join(str(v) for v in [key[0], key[1], key[2], key[3], kind.split(":")[0], vx[0], vx[1], keps, t3, ball, walk_max, below,
            fd(lambda r: r["pc"] > 0), fd(lambda r: r["pc_t3"]), fd(lambda r: r["pc_cell"]), last(lambda r: r["pc_cell"]),
            fd(lambda r: r["mvf"] > 0), fd(lambda r: r["mvf_t3"]), fd(lambda r: r["mvf_cell"]), last(lambda r: r["mvf_cell"]),
            p3v_(t3, kv, keps), fd(lambda r: r["vx_cell"]), last(lambda r: r["vx_cell"]), out[ds[-1]]["run"], ds[-1]]) + "\n")
    print(f"## {key[0]} [{key[1]}] {key[2]} at {key[3]} kind={kind}")
    print(f"   κ_rel at vertex [{vx[0]:.4g},{vx[1]:.4g}]  K·ε={keps:.1e}  tier3 run={t3}  ball √(2Kε/κ)={ball:.3e}  walk reached depth {walk_max}  cell run < ball from depth {below}")
    for f in ("pc", "mvf"):
        dec = fd(lambda r: r[f] > 0)
        p3 = fd(lambda r: r[f + "_t3"])
        pcf, pcl = fd(lambda r: r[f + "_cell"]), last(lambda r: r[f + "_cell"])
        print(f"   {f:4}: decided off 0 from depth {dec}; passes with tier-3 run from {p3}; with cell run over [{pcf}, {pcl}]")
    p3v = "0" if (t3 is not None and 0.5 * kv * t3 * t3 > keps) else None
    print(f"   vx  : passes with tier-3 run from {p3v}; with cell run over [{fd(lambda r: r['vx_cell'])}, {last(lambda r: r['vx_cell'])}]")
    if "--table" in sys.argv[0] or "TABLE" in __import__("os").environ:
        print("   depth src n   run         |κ|lo pc     |κ|lo mvf")
        for d in ds:
            r = out[d]
            print(f"   {d:5} {r['src']}  {r['n']:3} {r['run']:.3e}   {r['pc']:.4e}   {r['mvf']:.4e}")
