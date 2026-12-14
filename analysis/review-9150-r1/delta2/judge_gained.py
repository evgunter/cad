#!/usr/bin/env python3
"""Review 9150 r1 delta: every answer the head gives where the base refused, judged against exact::truth
(the POSE lines of brep_review_probe.rs). Usage: judge_gained.py HEAD/brep.txt BASE/brep.txt [OLDHEAD/brep.txt]"""
import sys, math, collections, re
sys.path.insert(0, __import__("os").path.dirname(__file__))
from oracle_brep import load, cls, answered, centred
U = 2.0 ** -53
hp, hd, hz, hn = load(sys.argv[1]); bp, bd, bz, bn = load(sys.argv[2])
old = load(sys.argv[3])[1] if len(sys.argv) > 3 else None
FAM = ["circle", "centre1.0", "centre0.8", "arc1.0", "arc0.8", "arc1.25"]; KIND = ["wall", "sphere", "cone"]
def judge(pose, eps, v):
    r, rho, depth, roots, rdepth = pose
    tr = [centred(x) for x in roots]; inspan = [x for x in tr if abs(x) < 1.0 - 1e-9]; edge = any(abs(abs(x) - 1.0) <= 1e-9 for x in tr)
    out = []
    if rdepth < 10 * eps: out.append("IN-BAND answered (rdepth %.3g < 10eps)" % rdepth)
    if v[0] == "Miss":
        if inspan and not edge: out.append("Miss on %d in-span true roots" % len(inspan))
    elif v[0] == "Certified":
        got = [centred(float(x) % (2 * math.pi)) for x in v[2:]]
        gin = [g for g in got if abs(g) < 1.0 - 1e-9]
        if len(gin) != len(inspan) and not edge: out.append("in-span count %d vs true %d" % (len(gin), len(inspan)))
        for g in got:
            off = min((min(abs(g - x), 2 * math.pi - abs(g - x)) for x in tr), default=float("inf")) * rho
            if off > eps + 16 * rho * U + 1e-15: out.append("root %.17g is %.3g m from the truth" % (g, off))
    return out
n = collections.Counter(); bad = []; tally = collections.Counter(); lost = collections.Counter(); lostrows = []
for key in hd:
    h, b = hd[key], bd[key]; eps = float(key[1].split("=")[1]); st, i, kind, fam = key[0].split(".")
    tag = (KIND[int(kind)], FAM[int(fam)], key[1])
    if answered(h) and not answered(b):
        n["refusal->answer"] += 1; tally[(tag[0], tag[1], h[0])] += 1
        if old is not None and old[key] != h: n["  of which new or changed since c05cdcbfb4"] += 1
        j = judge(hp[key[0]], eps, h)
        if j: bad.append((key, tag, hp[key[0]][:3], j, " ".join(h)[:70], "| base:", cls(b)))
    if answered(b) and not answered(h):
        n["answer->refusal"] += 1; lost[(tag, cls(b), " ".join(h)[:60])] += 1
    if answered(h) and answered(b) and cls(h) != cls(b): n["answer->other answer"] += 1; bad.append((key, tag, "ANSWER CHANGED", cls(b), " ".join(h)[:70]))
    if answered(h):
        n["head answers"] += 1
        j = judge(hp[key[0]], eps, h)
        if j: n["head answers flagged by the judge (all)"] += 1
    if answered(b):
        j = judge(bp[key[0]], eps, b)
        if j: n["base answers flagged by the judge (all)"] += 1
for k, v in sorted(n.items()): print(k, v)
print("gained by (surface, family, verdict):", sorted(tally.items(), key=lambda z: -z[1])[:12])
print("flagged among refusal->answer or changed answers: %d" % len(bad))
for r in bad[:40]: print("  ", r)
print("lost:"); 
for k, v in sorted(lost.items(), key=lambda z: -z[1])[:14]: print("  ", v, k)
