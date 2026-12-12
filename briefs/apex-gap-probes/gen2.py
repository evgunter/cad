#!/usr/bin/env python3
"""Targeted cone sets: dnoise (the sine at its rounding), csign (|c| at its rounding),
p6grid (planes stated THROUGH the apex, far along themselves), zsize (zero-size search)."""
import math, random, sys
from gen import hx, norm, cross, dot, add, rdir, perp, logu

def main(seed, out):
    r = random.Random(seed); lines = []; meta = []
    def emit(tag, eps, nums, **kw):
        lines.append("t%06d cone %s" % (len(lines), " ".join(hx(x) for x in [eps]+nums)))
        meta.append("t%06d\t%s\t%s" % (len(meta), tag, "\t".join("%s=%r" % kv for kv in kw.items())))
    def leaning(axis, rad, ang): return norm(add([c*math.cos(ang) for c in rad], axis, -math.sin(ang)))
    # A. the sine at its rounding
    for big in (0, 1):
        for i in range(12000):
            eps = r.choice([1e-12, 1e-12, 1e-9])
            axis = rdir(r); radial = perp(r, axis); rad2 = perp(r, axis)
            alpha = logu(r, 1e-3, 1.2)
            ext = logu(r, 10, 1e3) if not big else logu(r, 1e3, 1e6)
            Dt = eps/ext * logu(r, 0.2, 50) * r.choice([-1, 1])
            n = leaning(axis, rad2, alpha - Dt)
            if r.random() < 0.5: n = [-c for c in n]
            oc = r.random()
            off = 0.0 if oc < 0.3 else eps*abs(Dt)*logu(r, 0.2, 50)*r.choice([-1,1]) if oc < 0.8 else logu(r, 1e-18, 1e-9)*r.choice([-1,1])
            apex = [0.0]*3
            q = [-n[k]*off for k in range(3)]
            if r.random() < 0.3:
                T = logu(r, 1, 1e4); w = perp(r, n); q = [q[k] + T*w[k] for k in range(3)]
            at = apex if r.random() < 0.6 else add(apex, axis, ext*logu(r, 0.1, 30)*r.choice([-1,1]))
            emit("dnoise%d" % big, eps, q + n + apex + axis + radial + [alpha] + at + [ext], ext=ext)
    # B. |c| at its rounding
    for i in range(20000):
        eps = r.choice([1e-12, 1e-9, 1e-6])
        axis = rdir(r); radial = perp(r, axis); rad2 = perp(r, axis)
        edge = r.random() < 0.5
        ext = logu(r, 1e2, 1e3) if edge else logu(r, 1e-3, 1e3)
        alpha = (10*eps/ext)*logu(r, 1.5, 1e4) if edge else logu(r, 1e-9, 1e-1)
        t = r.choice([0.0, 1e-17, -1e-17, 3e-17, -3e-17, logu(r, 1e-18, 1e-14)*r.choice([-1,1])])
        n = norm(add(rad2, axis, t))
        if r.random() < 0.5: n = [-c for c in n]
        oc = r.random()
        off = 0.0 if oc < 0.15 else eps*alpha*logu(r, 0.05, 200)*r.choice([-1,1]) if oc < 0.8 else logu(r, 1e-30, 1e-9)*r.choice([-1,1])
        apex = [0.0]*3
        q = [-n[k]*off for k in range(3)]
        T = 0.0
        if r.random() < 0.4:
            T = logu(r, 1, 1e6); w = perp(r, n); q = [q[k] + T*w[k] for k in range(3)]
        hc = r.random()
        if hc < 0.25: at = apex
        elif hc < 0.75: at = add(apex, axis, ext*logu(r, 1.0, 30)*r.choice([-1,1]))   # window off the apex
        else: at = add(apex, axis, ext*r.uniform(0.9, 1.1)*r.choice([-1,1]))           # window's end near the apex
        emit("csign-edge" if edge else "csign", eps, q + n + apex + axis + radial + [alpha] + at + [ext], T=T)
    # D. planes stated THROUGH the apex, far along themselves
    for eps in (1e-6, 1e-9, 1e-12):
        for alpha in (1e-4, 1e-3, 1e-2, 0.1, 0.5, 1.0):
            for cls, tr in (("point", 0.5), ("point-near", 1e-3), ("tangent", 0.0), ("pair-near", -1e-3), ("pair", -0.5), ("axisnormal", None)):
                for T in (0.0, 1.0, 10.0, 100.0, 1e3, 1e4, 1e5, 1e6):
                    for lever in (1.0, 100.0):
                        for rep in range(12):
                            axis = rdir(r); radial = perp(r, axis); rad2 = perp(r, axis)
                            apex = [0.0]*3 if rep < 4 else [r.uniform(-1,1)*logu(r, 0.1, 100) for _ in range(3)]
                            n = axis if tr is None else leaning(axis, rad2, alpha + tr*alpha)
                            w = perp(r, n)
                            q = [apex[k] + T*w[k] for k in range(3)]
                            dec = rep % 3 == 2
                            if dec: q = [round(c, 4) for c in q] if all(round(c,4) == c for c in apex) else q
                            emit("p6", eps, q + n + apex + axis + radial + [alpha] + apex + [lever],
                                 e=eps, alpha=alpha, cls=cls, T=T, lever=lever, origin=(rep < 4))
    open(out, "w").write("\n".join(lines) + "\n"); open(out + ".meta", "w").write("\n".join(meta) + "\n")
if __name__ == "__main__":
    main(int(sys.argv[1]), sys.argv[2])
