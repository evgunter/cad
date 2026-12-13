#!/usr/bin/env python3
"""Review 9150 r1: the PR's table (a). F(anchor) of an ellipse (b = 0.3a, axis-aligned frame, stored numbers exact)
against a sphere, in metres ((|P-o|^2 - r^2)/2r), against an mp oracle. Usage: oracle_table_a.py FILE..."""
import sys, statistics, collections
from fractions import Fraction
import mpmath as mp
mp.mp.dps = 60
M = lambda x: mp.mpf(Fraction(float(x)))
for path in sys.argv[1:]:
    res = collections.defaultdict(list); jb = collections.defaultdict(list)
    for l in open(path):
        kv = dict(x.split("=", 1) for x in l.split()[1:])
        a = float(kv["a"]); th = M(kv["anchor"]); S = [float(x) for x in kv["S"].split(",")]; o = [M(x) for x in kv["o"].split(",")]; r = M(kv["r"])
        b = 0.3 * a
        if kv["held"] == "arc":
            P = (M(S[0]) + M(a) * (mp.cos(th) - 1), M(S[1]) + M(b) * mp.sin(th), M(S[2]))
        else:
            P = (M(S[0] - a) + M(a) * mp.cos(th), M(S[1]) + M(b) * mp.sin(th), M(S[2]))
        ex = (sum((P[i] - o[i]) ** 2 for i in range(3)) - r * r) / (2 * r)
        near = "near" if abs(float(kv["anchor"])) < 1e-3 else "far"
        res[(kv["held"], a, near)].append(float(abs(M(kv["a0"]) - ex)))
        if "jet" in kv: jb[(kv["held"], a, near)].append((float(abs(M(kv["jet"]) - ex)), float(kv["bound"]), float(kv["noise"])))
    print(path)
    for k in sorted(res):
        v = res[k]; extra = ""
        if k in jb:
            j = jb[k]; extra = " | jet err max %.2g, its bound median %.2g, whole-turn noise %.2g" % (max(x[0] for x in j), statistics.median(x[1] for x in j), j[0][2])
        print("  %-6s a=%-6g %-4s |a0 - exact| median %.2g max %.2g (n=%d)%s" % (k[0], k[1], k[2], statistics.median(v), max(v), len(v), extra))
