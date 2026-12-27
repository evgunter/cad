#!/usr/bin/env python3
"""Compares two outputs (`box1`: one output that holds both) of `review_own_point_c6_probes` (base, head).

f64 mode: columns case, swap, note, shape, whole answer, verdicts, open.
box mode: columns case, swap, note, shape, open, then each member shape.
"""
import sys
from collections import Counter

mode, base, head = sys.argv[1:4]
rows = lambda p: [l.rstrip("\n").split("\t") for l in open(p)]
b, h = rows(base), rows(head)
if mode == "box1":
    # One binary read both ways: base shape and open, head shape and open.
    b = [x[:5] for x in b]
    h = [x[:3] + x[5:] for x in h]
assert len(b) == len(h), (len(b), len(h))
if mode == "f64":
    c = Counter()
    shown = 0
    for x, y in zip(b, h):
        assert x[:3] == y[:3]
        c["rows"] += 1
        c["class " + x[3].split(" (")[0].split(" beside")[0]] += 1
        if x[3] != y[3]:
            c["SHAPE MOVED"] += 1
            if shown < 20:
                shown += 1
                print("SHAPE", x[:4], "->", y[3])
        elif x[4] != y[4]:
            c["ANSWER MOVED (same shape)"] += 1
            if shown < 20:
                shown += 1
                print("ANSWER", x[:3], "\n ", x[4][:600], "\n ", y[4][:600])
        if x[6] != y[6]:
            c["open list moved"] += 1
            if c["open list moved"] <= 5:
                print("OPEN", x[:4], "|", x[6], "->", y[6])
        if x[5] != y[5]:
            c["verdict list moved"] += 1
            vb, vh = x[5].split(","), y[5].split(",")
            lost = Counter(vb) - Counter(vh)
            gained = Counter(vh) - Counter(vb)
            c["verdicts gained in head"] += sum(gained.values())
            for k in lost:
                c["lost " + k] += lost[k]
            for k in gained:
                c["gained " + k] += gained[k]
            # Whether what is left is the base's in its order.
            it = iter(vb)
            if not all(v in it for v in vh):
                c["head verdicts no subsequence of base's"] += 1
    for k, v in sorted(c.items()):
        print(f"{v:8d}  {k}")
else:
    c = Counter()
    for x, y in zip(b, h):
        assert x[:3] == y[:3], (x[:3], y[:3])
        bm, hm = x[3].startswith("met"), y[3].startswith("met")
        c[f"base {'met' if bm else x[3]} / head {'met' if hm else y[3]}"] += 1
        if bm and x[3] != y[3]:
            c["BASE ANSWERED AND HEAD DIFFERS"] += 1
            print("MOVED", x[:5], "->", y[3:5])
        if bm and x[4] != y[4]:
            c["base answered, open list differs"] += 1
        if hm:
            clean = y[4] == ""
            members = y[5:]
            other = [m for m in members if m.split(" ", 1)[1].split(" @")[0] != y[3]]
            answered = [m for m in other if " met " in m]
            tag = ("new" if not bm else "old") + (" clean" if clean else " open")
            c[f"head answers ({tag})"] += 1
            if answered:
                c[f"MEMBER ANSWERS OTHERWISE ({tag})"] += 1
                print("MEMBER", tag, y[:5], "\n   ", "\n    ".join(m for m in members))
            elif other:
                c[f"member refuses or panics ({tag})"] += 1
                if not bm and c[f"member refuses or panics ({tag})"] <= 40:
                    print("REFUSING", tag, x[3], "|", y[:5], "\n   ", "\n    ".join(m for m in members))
    for k, v in sorted(c.items()):
        print(f"{v:8d}  {k}")
