#!/usr/bin/env python3
"""The readings of one refused cell, family then members: show.py DIR REASON
[near=all|some] [index]; and, over every such cell, how wide the family reads a
quantity against the hull of what the members read: show.py DIR REASON stat QTY SIDE."""
import glob, re, sys
d, reason = sys.argv[1:3]
def load(p):
    res, cur = {}, None
    for line in open(p):
        f = line.rstrip("\n").split("\t")
        if f[1] == "FORCED": cur = f[2] + " " + f[3]; res[cur] = dict(near=f[4], la=f[5], lb=f[6], rec=[], out="", why="")
        elif f[1] == "FORCED-OUT": res[cur]["out"] = f[2]; cur = None
        elif cur and f[1] == "FORCED-SPLIT": res[cur]["why"] = " ".join(x for x in f[2:] if x)
        elif cur and f[1] == "REC": res[cur]["rec"].append(f[2:])
    return res
fam = load(f"{d}/force-family.log"); ks = sorted(glob.glob(f"{d}/force-m*.log"), key=lambda p: int(re.search(r"m(\d+)\.log", p)[1])); mem = [load(p) for p in ks]
sel = [c for c, r in fam.items() if r["out"] == "split" and reason in r["why"] and all(not m[c]["out"].startswith("not-near") for m in mem)]
num = lambda s, q: [tuple(map(float, x)) for x in re.findall(re.escape(q) + r"=\[([^,]+),([^\]]+)\]", s)]
if len(sys.argv) > 4 and sys.argv[3] == "stat":
    what, q = sys.argv[4].split(":"); side = sys.argv[5]; out = []
    for c in sel:
        g = lambda r: [v for x in r["rec"] if x[0] == side and x[1] == what for v in num(x[2], q)]
        a, bs = g(fam[c]), [g(m[c]) for m in mem]
        if a and all(bs):
            a, b = a[0], [b[0] for b in bs]
            out.append((a[1] - a[0], max(x[1] for x in b) - min(x[0] for x in b), max(x[1] - x[0] for x in b)))
    med = lambda i: sorted(o[i] for o in out)[len(out) // 2]
    print(f"{len(out)} cells near at every member: {what}.{q} median width: family {med(0):.3g}, members' hull {med(1):.3g}, one member {med(2):.3g}" if out else "none")
else:
    i = int(sys.argv[3]) if len(sys.argv) > 3 else 0; c = sel[i]; print(len(sel), "cells;", c)
    for name, r in [("family", fam[c])] + [(re.search(r"m(\d+)", k.split("/")[-1])[0], m[c]) for k, m in zip(ks, mem)]:
        print("--", name, r["out"], r["why"][:170], "|", r["near"], r["la"], r["lb"])
        for x in r["rec"]: print("    ", " ".join(re.sub(r"(-?\d\.\d{3})\d*(e-?\d+)", r"\1\2", y) for y in x))
