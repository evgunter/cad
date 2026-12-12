#!/usr/bin/env python3
"""Reviewer's exact oracle: rationals for every stored number, 80-digit sqrt/sin/cos.
Judges each cone and sphere body by the documented rows read exactly."""
import struct, sys, collections
from fractions import Fraction as F
from math import isqrt

EPSF = F(2)**-52
def unhx(h): return struct.unpack("<d", struct.pack("<Q", int(h,16)))[0]
def fr(h): return F(unhx(h))
SC = 10**90
def rnd(x): return F(int(x*SC), SC)
def fsqrt(x):
    if x <= 0: return F(0)
    x = F(x); k = 10**90
    return F(isqrt(x.numerator*x.denominator*k*k), x.denominator*k)
def sincos(a):
    s = F(0); c = F(0); term = F(1); i = 0
    while True:
        if i % 2 == 0: c += term if (i//2) % 2 == 0 else -term
        else: s += term if (i//2) % 2 == 0 else -term
        i += 1; term = rnd(term * a / i)
        if abs(term) < F(1, 10**85) and i > 4: break
    return s, c
def dot(a,b): return sum(x*y for x,y in zip(a,b))
def sub(a,b): return [x-y for x,y in zip(a,b)]
def cross(a,b): return [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]

class Edge:
    def __init__(s): s.e = F(10**9); s.why = ""
    def cls(s, m, eps, name, K=10):
        for t in (eps, K*eps):
            d = abs(m/t - 1)
            if d < s.e: s.e = d; s.why = name
        return 'Z' if m <= eps else ('B' if m < K*eps else 'P')

def cone(x, stored, info):
    eps = F(x[0]); q = x[1:4]; n = x[4:7]; alpha = x[16]; at = x[17:20]; lever = x[20]
    apex = stored[0:3]; ax = stored[3:6]
    E = Edge(); ext = lever
    al = fsqrt(dot(ax,ax)); a = [rnd(c/al) for c in ax]
    sa, ca = sincos(alpha)
    for nm, m in (("pn_aperture_sin", sa), ("pn_aperture_cos", ca)):
        k = E.cls(abs(m)*ext, eps, nm)
        if m < 0 and k == 'P': return "Err:DegenerateOperand", E
        if k == 'Z': return "Err:ConeAtTheBand", E
        if k == 'B': return "Escalated:"+nm, E
    delta = dot(sub(apex,q), n)
    c = dot(a,n); s = fsqrt(dot(cross(a,n),cross(a,n)))
    D = sa*s - ca*abs(c); M = sa*s + ca*abs(c)
    info.update(delta=delta, D=D, M=M, c=c, s=s)
    k = E.cls(abs(delta), eps, "pn_apex_on_plane")
    if k == 'B': return "Escalated:pn_apex_on_plane", E
    if k == 'Z':
        k = E.cls(abs(D)*ext + abs(delta), eps, "pn_apex_section")
        if k == 'B': return "Escalated:pn_apex_section", E
        if k == 'Z': verdict = 0
        else:
            k2 = E.cls(max(abs(D)*ext - abs(delta), F(0)), eps, "pn_apex_section_floor")
            if k2 != 'P': return "Escalated:pn_apex_section_floor", E
            verdict = 1 if D > 0 else -1
        size = abs(delta)
        if verdict == -1: m, row, out = size/abs(D), "pn_apex_point_reach", "ApexPoint"
        elif verdict == 0: m, row, out = size/M, "pn_apex_tangent_reach", "ApexTangentLine"
        else:
            row, out = "pn_apex_pair_reach", "ApexLinePair"
            far = size/D; near = size/M
            base = dot(sub(at,apex), a); lo = base - lever; hi = base + lever
            rho = max(lo, -hi, F(0))/ca
            unlike = (delta <= 0) != (c <= 0)
            plus, minus = (near, far) if unlike else (far, near)
            start = max(F(0) if hi <= 0 else max(plus-rho, F(0)),
                        F(0) if -lo <= 0 else max(minus-rho, F(0)),
                        near if max(lo,-hi) <= 0 else F(0))
            sig2 = D*M/(sa*sa)
            tiny = F(2)**-1022
            lean = 2*s*size/(sa*max(rho, tiny))
            offset = 2*size/(fsqrt(sig2) + fsqrt(max(sig2-lean, F(0))))
            tau = F(6)
            turn = (4*ca + 5*sa + 6*s*sa)/fsqrt(sig2) + (6+tau)*sa/s + (12+tau)*sa + 4
            gen = max(abs(lo),abs(hi))/ca
            az = EPSF/2*turn*gen
            m = min(far, start+offset) + az
            info.update(pair=(far, start+offset, az), unlike=unlike, window=(lo,hi))
        info.update(reach=m, row=row)
        k = E.cls(m, eps, row)
        if k == 'Z': return out, E
        if k == 'B': return "Escalated:"+row, E
    # step 3
    notcircle = E.cls(s*ext, eps, "pn_axis_normal(ext)") != 'Z'
    if not notcircle:
        if c == 0: return "?", E
        t = abs(delta/c); rim = t*sa/ca
        if E.cls(s*max(ext, t+rim), eps, "pn_axis_normal(arm)") == 'Z' and E.cls(s*max(ext, rim), eps, "pn_axis_normal(arm)") == 'Z':
            return "AxisNormalCircle", E
        return "?", E
    k = E.cls(abs(D)*ext, eps, "pn_conic_type")
    if k == 'B': return "Escalated:pn_conic_type", E
    if k == 'Z' or D > 0: return "OpenConic", E
    return "TiltedEllipse", E

def sphere(x, stored, info):
    eps = F(x[0]); q = x[1:4]; n = x[4:7]; r = x[16]; c = stored[0:3]
    E = Edge(); s = dot(sub(c,q), n); m = r - abs(s); info.update(delta=s, m=m)
    k = E.cls(abs(m), eps, "ps_center_gap")
    if k == 'B': return "Escalated:ps_center_gap", E
    if k == 'Z': return "TangentPoint", E
    return ("Circle" if m > 0 else "Empty"), E

def main(bodies, *outs):
    B = [l.split() for l in open(bodies)]
    O = [[l.rstrip("\n").split("\t") for l in open(o)] for o in outs]
    res = open(bodies + ".oracle.tsv", "w")
    for i, b in enumerate(B):
        kind = b[1]
        if kind not in ("cone", "sphere"): continue
        x = [fr(h) for h in b[2:]]
        stored = [fr(h) for h in O[0][i][3].split(",")]
        info = {}
        want, E = (cone if kind == "cone" else sphere)(x, stored, info)
        fl = lambda v: "%.6e" % float(v) if v is not None else "-"
        res.write("\t".join([b[0], kind, want, "%.3e" % float(E.e), E.why, fl(info.get("delta")), fl(info.get("D")), fl(info.get("M")), fl(info.get("reach")), info.get("row","-"), fl(info.get("c"))] + [o[i][2] for o in O]) + "\n")
if __name__ == "__main__":
    main(*sys.argv[1:])
