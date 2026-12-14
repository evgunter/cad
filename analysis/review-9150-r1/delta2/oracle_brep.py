#!/usr/bin/env python3
"""Review 9150 r1: head-vs-base diff of the conic x quadric doors (brep_review_probe.rs),
and an mp oracle of the zero-lane roots on axis-aligned conics.
Usage: oracle_brep.py HEAD/brep.txt BASE/brep.txt"""
import sys, math, collections, re
from fractions import Fraction
import mpmath as mp
mp.mp.dps = 60
M = lambda x: mp.mpf(Fraction(float(x)))
U = 2.0 ** -53

def load(path):
    poses, doors, zero, noise = {}, {}, {}, {}
    for line in open(path):
        t = line.split()
        if t[0] == "POSE":
            kv = dict(x.split("=", 1) for x in t[2:] if "=" in x and not x.startswith("truth"))
            m = re.search(r"truth=\[(.*?)\]", line)
            roots = [float(x) for x in m.group(1).split(",") if x.strip()]
            poses[t[1]] = (float(kv["r"]), float(kv["rho"]), float(kv["depth"]), roots, float(kv["rdepth"]))
        elif t[0] == "DOOR":
            doors[(t[1], t[2])] = t[3:]
        elif t[0] == "ZERO":
            kv = dict(x.split("=", 1) for x in t[1:11])
            key = tuple(kv[k] for k in ("a", "held", "d", "surf", "eps"))
            zero[key] = (kv, t[11:])
        elif t[0] == "NOISE":
            noise[" ".join(t[1:4])] = " ".join(t[4:])
    return poses, doors, zero, noise

def cls(v):
    if v[0] == "Certified": return "Certified%s" % v[1]
    if v[0] in ("Miss", "On"): return v[0]
    return v[0] + ":" + re.sub(r"\{.*", "", v[1]) if len(v) > 1 else v[0]
def answered(v): return v[0] in ("Certified", "Miss", "On")
def centred(x): return x - 2 * math.pi if x > math.pi else x

def judge(pose, eps, v):
    """None if fine/refused; else a description of a wrong answer (out-of-band poses only)."""
    r, rho, depth, roots, rdepth = pose
    eps = float(eps.split("=")[1])
    inspan = [centred(x) for x in roots if abs(centred(x)) <= 1.0]
    edge = any(abs(abs(centred(x)) - 1.0) < 1e-6 for x in roots)
    if v[0] == "Miss":
        return "Miss on %d true roots" % len(inspan) if inspan and rdepth >= 10 * eps and not edge else None
    if v[0] == "Certified":
        got = [float(x) for x in v[2:]]
        if len(got) != len(inspan) and rdepth >= 10 * eps and not edge: return "count %d vs %d" % (len(got), len(inspan))
        worst = 0.0
        for g in got:
            if inspan: worst = max(worst, min(abs(centred(g) - x) for x in inspan) * rho)
        return ("root %.3g m off" % worst) if worst > eps + 16 * rho * U + 1e-15 else None
    return None

def main():
    hp, hd, hz, hn = load(sys.argv[1]); bp, bd, bz, bn = load(sys.argv[2])
    assert hp.keys() == bp.keys() and hd.keys() == bd.keys(), "keys differ"
    FAM = ["circle", "centre1.0", "centre0.8", "arc1.0", "arc0.8", "arc1.25"]; KIND = ["wall", "sphere", "cone"]
    print("== NOISE (head | base)")
    for k in hn: print("  ", k, "|", hn[k], "|", bn.get(k))
    trans = collections.Counter(); lost = []; gained = []; wrong_h = []; wrong_b = []; same = 0; bits = 0
    for key in hd:
        h, b = hd[key], bd[key]; pose = hp[key[0]]
        st, i, kind, fam = key[0].split(".")
        tag = (KIND[int(kind)], FAM[int(fam)], key[1])
        if h == b: same += 1
        elif cls(h) == cls(b): bits += 1
        else:
            trans[(cls(b), cls(h))] += 1
            if answered(b) and not answered(h): lost.append((tag, key[0], pose[:3], pose[4], cls(b), cls(h)))
            if answered(h) and not answered(b): gained.append((tag, key[0], cls(b), cls(h)))
        jh, jb = judge(pose, key[1], h), judge(pose, key[1], b)
        if jh: wrong_h.append((tag, key[0], pose[:3], pose[4], jh, " ".join(h)[:60], "| base:", cls(b), jb))
        if jb: wrong_b.append((tag, key[0], jb))
    print("== DOORS: %d calls; identical %d; same verdict other bits %d; verdict moved %d" % (len(hd), same, bits, sum(trans.values())))
    for (b, h), n in sorted(trans.items(), key=lambda z: -z[1]): print("   %5d  %s -> %s" % (n, b, h))
    def by(rows):
        c = collections.Counter((r[0]) for r in rows); return sorted(c.items(), key=lambda z: -z[1])
    print("== answered on base, refused on head: %d" % len(lost))
    for k, n in by(lost): print("   %4d %s" % (n, k))
    for r in lost[:25]: print("     ", r)
    print("== refused on base, answered on head: %d" % len(gained))
    for k, n in by(gained): print("   %4d %s" % (n, k))
    print("== judged wrong on head: %d ; on base: %d" % (len(wrong_h), len(wrong_b)))
    for r in wrong_h[:30]: print("     ", r)
    hb = set((r[0], r[1]) for r in wrong_b)
    print("   of head's, also wrong on base: %d" % sum(1 for r in wrong_h if (r[0], r[1]) in hb))
    for r in wrong_h:
        if (r[0], r[1]) not in hb: print("   HEAD-ONLY", r)
    hh = set((r[0], r[1]) for r in wrong_h)
    for r in wrong_b:
        if (r[0], r[1]) not in hh: print("   BASE-ONLY", r, cls(hd[(r[1], r[0][2])]))
    # the zero lane on axis-aligned conics
    print("== ZERO lane (a, held, d, surf, eps): head verdict [max root err m] | base verdict [max root err m]")
    cache = {}
    def truth(kv):
        key = (kv["a"], kv["held"], kv["d"], kv["surf"])
        if key in cache: return cache[key]
        a = float(kv["a"]); S = [float(x) for x in kv["S"].split(",")]; o = [M(x) for x in kv["o"].split(",")]; r = M(kv["r"]); w = float(kv["w"])
        if kv["held"] == "arc":
            P = lambda th: (M(S[0]) + M(a) * (mp.cos(th) - 1), M(S[1]) + M(a) * mp.sin(th), M(S[2]))
        else:
            cx = S[0] - a  # the stored centre, as f64 forms it
            P = lambda th: (M(cx) + M(a) * mp.cos(th), M(S[1]) + M(a) * mp.sin(th), M(S[2]))
        def G(th):
            p = P(th); s = (p[0] - o[0]) ** 2 + (p[1] - o[1]) ** 2
            if kv["surf"] == "0": s += (p[2] - o[2]) ** 2
            return s - r * r
        cache[key] = G; return G
    def err(kv, v):
        if v[0] != "Certified": return None
        G = truth(kv); a = float(kv["a"]); got = [M(x) for x in v[2:]]
        worst = 0.0
        for g in got:
            x = g
            for _ in range(60):
                d = (G(x + mp.mpf(10) ** -30) - G(x - mp.mpf(10) ** -30)) / (2 * mp.mpf(10) ** -30)
                if d == 0: break
                x = x - G(x) / d
            worst = max(worst, float(abs(x - g) * a))
        return "%.1e" % worst
    rows = collections.defaultdict(list)
    for key in hz:
        (kv, hv), (_, bv) = hz[key], bz[key]
        rows[(key[0], key[1], key[4], key[3])].append((cls(hv), err(kv, hv), cls(bv), err(kv, bv), hv == bv))
    for k in sorted(rows, key=lambda z: (float(z[0]), z[1], z[3], -float(z[2]))):
        print("  a=%s %s eps=%s surf=%s: " % k + " ; ".join("%s[%s]|%s[%s]%s" % (h.replace("Certified","C").replace("Unsettled:","U:"), he, b.replace("Certified","C").replace("Unsettled:","U:"), be, "=" if eq else "") for h, he, b, be, eq in rows[k]))
if __name__ == "__main__": main()
