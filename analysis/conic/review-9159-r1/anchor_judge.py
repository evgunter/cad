#!/usr/bin/env python3
"""review-9159-r1: judge anchor.txt (anchor_probe_it.rs) at 60 digits."""
import sys, struct, collections
from mpmath import mp, mpf, sin, cos, sqrt, atan2
mp.dps = 60
U = mpf(2)**-53
def f(hx): return struct.unpack('>d', bytes.fromhex(hx))[0]
def m(hx): return mpf(f(hx))
def v3(t, i): return [m(t[i]), m(t[i+1]), m(t[i+2])]
def dot(a, b): return sum(x*y for x, y in zip(a, b))
def sub(a, b): return [x-y for x, y in zip(a, b)]
def add(a, b): return [x+y for x, y in zip(a, b)]
def sc(a, k): return [x*k for x in a]
def cross(a, b): return [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
def norm(a): return sqrt(dot(a, a))
worst = collections.defaultdict(lambda: (mpf(0), ''))
def rec(k, v, w):
    if v > worst[k][0]: worst[k] = (v, w)
pose = {}
res = []
ivw = collections.defaultdict(lambda: (0.0, ''))
for line in open(sys.argv[1]):
    t = line.split()
    if t[0] == 'REFUSED': continue
    if t[1] == 'POSE':
        P = dict(r=f(t[2]), tilt=f(t[3]), cs=f(t[4]), off=f(t[5]), xi=f(t[6]), q=v3(t, 7), n=v3(t, 10), o=v3(t, 13), a=v3(t, 16), rad=m(t[19]))
        P['desc'] = f"{t[0]} r={P['r']:g} tilt={P['tilt']:g} cs={P['cs']:g} off={P['off']:g} xi={P['xi']:.6g}"
        pose = P
    elif t[1] == 'PIVOT':
        pose['pivot'] = v3(t, 2)
    elif t[1] == 'STORED':
        pose.update(A=v3(t, 2), en=v3(t, 5), u=v3(t, 8), v=v3(t, 11), sa=m(t[14]), sb=m(t[15]), c0=m(t[16]), s0=m(t[17]))
        P = pose
        def plane_res(X): return dot(sub(X, P['q']), P['n'])/norm(P['n'])
        def wall_res(X): return norm(cross(sub(X, P['o']), P['a']))/norm(P['a']) - P['rad']
        P['plane_res'] = plane_res; P['wall_res'] = wall_res
        A = P['A']
        scale = U*(norm(A) + norm(P['o']) + norm(P['q']) + P['rad'])
        key = 'held' if abs(abs(P['xi']) - 1) < 0.6 and abs(P['xi']) >= 1 - P['tilt'] else ('past' if abs(P['xi']) > 1 else 'unheld')
        rec(('anchor plane residual / u(|A|+|o|+|q|+r)', key), abs(plane_res(A))/scale, P['desc'])
        rec(('anchor wall residual / u(|A|+|o|+|q|+r)', key), abs(wall_res(A))/scale, P['desc'])
        rec(('|c0^2+s0^2-1| / u', key), abs(P['c0']**2 + P['s0']**2 - 1)/U, P['desc'])
        rec(('s0 minimum check: sqrt(|c|/2) - s0 (positive = under)', key), sqrt(mpf(P['tilt'])/2)*mpf('0.99') - P['s0'], P['desc'])
        # the phase is the anchor's anomaly on the TRUE section: centre implied on the axis and on the plane
        C = sub(sub(A, sc(P['u'], P['sa']*P['c0'])), sc(P['v'], P['sb']*P['s0']))
        rec(('implied centre off the axis / u*semi_major', key), norm(cross(sub(C, P['o']), P['a']))/norm(P['a'])/(U*P['sa']), P['desc'])
        rec(('implied centre off the plane / u(|A|+|o|+|q|+r)', key), abs(plane_res(C))/scale, P['desc'])
        # distance of anchor from pivot level along the axis, in r
        lev = dot(sub(A, P['pivot']), P['a'])/norm(P['a'])
        rec(('anchor axial distance from pivot level / r', key), abs(lev)/P['rad'], P['desc'])
    elif t[1] == 'PT':
        P = pose; tt = m(t[2]); X = v3(t, 3)
        own = U*(norm(X) + norm(P['o']) + norm(P['q']) + P['rad'])
        near = 'near anchor' if abs(tt) <= 0.11 else 'mirror branch'
        rec(('point plane residual / u(|p|+|o|+|q|+r)', near), abs(P['plane_res'](X))/own, P['desc'] + f" t={float(tt):g}")
        rec(('point wall residual / u(|p|+|o|+|q|+r)', near), abs(P['wall_res'](X))/own, P['desc'] + f" t={float(tt):g}")
        # along-arc error against the exact stored locus
        d = 2*sin(tt/2)**2; s = sin(tt)
        ku = -(P['c0']*d + P['s0']*s); kv = P['c0']*s - P['s0']*d
        Xe = add(P['A'], add(sc(P['u'], P['sa']*ku), sc(P['v'], P['sb']*kv)))
        rec(('point miss vs stored locus at t / u(|p|+|p-A|)', near), norm(sub(X, Xe))/(U*(norm(X)+norm(sub(X, P['A'])))) if norm(X) > 0 else mpf(0), P['desc'] + f" t={float(tt):g}")
        rec(('point miss vs stored locus at t / (u*semi_major)', near), norm(sub(X, Xe))/(U*P['sa']), P['desc'] + f" t={float(tt):g}")
    elif t[1] == 'RES':
        ra, rm, lo, hi, mm = [f(x) for x in t[2:7]]
        res.append((hi, ra, rm, mm, pose['desc']))
    elif t[1] == 'IV':
        r, tilt, xi = f(t[2]), f(t[3]), f(t[4])
        wa, wp = f(t[15]), f(t[16])
        k = (r, tilt)
        if wa > ivw[k][0]: ivw[k] = (wa, f"xi={xi:.6g} phase width {wp:.3g}")
for k in sorted(worst, key=str):
    v, w = worst[k]; print(f"{float(v):12.4g}  {k}  @ {w}")
print("resolution over ±10 m of arc: at the anchor vs at the mirror point (t=-2θ0), in units of u*semi_major; centre-held would be 64+")
byhi = collections.defaultdict(list)
for hi, ra, rm, mm, d in res: byhi[hi].append((ra/(float(U)*hi), rm/(float(U)*hi), mm))
for hi in sorted(byhi)[::max(1, len(byhi)//14)]:
    xs = byhi[hi]; print(f"  semi_major {hi:9.3g}: anchor {min(x[0] for x in xs):9.3g}..{max(x[0] for x in xs):9.3g}   mirror {min(x[1] for x in xs):9.3g}..{max(x[1] for x in xs):9.3g}  (mirror t {min(x[2] for x in xs):.3g}..{max(x[2] for x in xs):.3g})")
print("Interval anchor width (max coord) by (r, tilt):")
for k in sorted(ivw): print(f"  r={k[0]:g} tilt={k[1]:g}: {ivw[k][0]:.3g}  ({ivw[k][0]/(2.2e-16*max(1,k[0])):.3g} ulp of max(1,r))  {ivw[k][1]}")
