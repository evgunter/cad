#!/usr/bin/env python3
"""review-9159-r1: judge oracle.txt (oracle_dump.rs) at 60 digits.
usage: oracle_judge.py oracle.txt K N   (ellipses with id % N == K)"""
import sys, struct, collections
from mpmath import mp, mpf, sin, cos, atan2, sqrt, atan, pi
mp.dps = 60
U = mpf(2) ** -53
def f(hx): return struct.unpack('>d', bytes.fromhex(hx))[0]
def m(hx): return mpf(f(hx))
def v3(t, i): return [m(t[i]), m(t[i+1]), m(t[i+2])]
def dot(a, b): return a[0]*b[0] + a[1]*b[1] + a[2]*b[2]
def add(a, b): return [a[i]+b[i] for i in range(3)]
def sub(a, b): return [a[i]-b[i] for i in range(3)]
def sc(a, k): return [x*k for x in a]
def norm(a): return sqrt(dot(a, a))

K, N = int(sys.argv[2]), int(sys.argv[3])
worst = collections.defaultdict(lambda: (mpf(0), ''))
def rec(key, val, where):
    if val > worst[key][0]: worst[key] = (val, where)

class E: pass
e = None
ctx = {}
def ks(t):
    d = 2*sin(t/2)**2; s = sin(t)
    return (-(e.c0*d + e.s0*s), e.c0*s - e.s0*d)
def P(t):
    k, s = ks(t)
    return add(e.A, add(sc(e.u, e.a*k), sc(e.v, e.b*s)))
def SC(t):
    return (e.s0*cos(t) + e.c0*sin(t), e.c0*cos(t) - e.s0*sin(t))
def D1(t):
    S, C = SC(t); return add(sc(e.u, -e.a*S), sc(e.v, e.b*C))
def D2(t):
    S, C = SC(t); return add(sc(e.u, -e.a*C), sc(e.v, -e.b*S))
def perp(x, w):
    if w is None: return x
    return sub(x, sc(w, dot(w, x)))
def Fjet(kind, t):
    if kind == 'H':
        o, n = ctx['o'], ctx['n']
        return [dot(sub(P(t), o), n), dot(D1(t), n), dot(D2(t), n), -dot(D1(t), n)]
    o, w = ctx['o'], ctx['w']
    x = perp(sub(P(t), o), w); d1 = perp(D1(t), w); d2 = perp(D2(t), w); d3 = sc(d1, -1)
    return [dot(x, x), 2*dot(x, d1), 2*(dot(d1, d1) + dot(x, d2)), 2*(3*dot(d1, d2) + dot(x, d3))]

skip = True
for line in open(sys.argv[1]):
    t = line.split()
    if t[1] == 'STORED':
        eid = int(t[0][1:]); skip = (eid % N != K)
        if skip: continue
        e = E(); e.id = t[0]
        e.A = v3(t, 2); e.n = v3(t, 5); e.u = v3(t, 8); e.v = v3(t, 11)
        e.a = m(t[14]); e.b = m(t[15]); e.c0 = m(t[16]); e.s0 = m(t[17]); e.th0 = f(t[18])
        e.desc = f"{e.id} |A|={float(norm(e.A)):.1e} a={float(e.a):.0e} b/a={float(e.b/e.a):.3g} th0={e.th0:.9g}"
        e.band = 'th0=0' if e.th0 == 0 else 'general'
        e.thin = 'thin' if e.b/e.a < 0.01 else 'fat'
        continue
    if skip: continue
    if t[1] == 'SPD':
        e.lo = m(t[2]); e.hi = m(t[3]); continue
    if t[1] == 'PT':
        tt = m(t[2]); p = v3(t, 3); d1 = v3(t, 6); d2 = v3(t, 9); az = m(t[12]); spd = m(t[13])
        rerr = v3(t, 14); rb = m(t[17])
        pe = P(tt)
        own = norm(p) + norm(sub(p, e.A))
        miss = norm(sub(p, pe))
        near = 'near' if abs(tt) <= 0.9 else 'far'
        if own > 0:
            rec(('P miss / u(|p|+|p-A|)', e.band, e.thin, near), miss/(U*own), e.desc + f" t={float(tt)}")
        # running bound: componentwise
        for i in range(3):
            if rerr[i] > 0: rec(('P comp miss / running bound', e.band, near), abs(p[i]-pe[i])/rerr[i], e.desc + f" t={float(tt)}")
            elif p[i] != pe[i]: rec(('P comp miss with ZERO running bound', e.band, near), mpf(1), e.desc + f" t={float(tt)}")
        de = D1(tt); d2e = D2(tt)
        rec(('D1 miss / u|D1|', e.band, near), norm(sub(d1, de))/(U*norm(de)), e.desc + f" t={float(tt)}")
        rec(('D1 miss / u*speed_hi', e.band, near), norm(sub(d1, de))/(U*e.hi), e.desc + f" t={float(tt)}")
        rec(('D2 miss / u*speed_hi', e.band, near), norm(sub(d2, d2e))/(U*e.hi), e.desc + f" t={float(tt)}")
        # azimuth
        w = sub(p, e.A); x = e.a*e.c0 + dot(w, e.u); y = e.b*e.s0 + dot(w, e.v)
        aze = atan2(y/e.b, x/e.a) - atan2(e.s0, e.c0)
        while aze - tt > pi: aze -= 2*pi
        while aze - tt < -pi: aze += 2*pi
        spe = sqrt((e.a*SC(tt)[0])**2 + (e.b*SC(tt)[1])**2)
        if abs(abs(tt) - pi) > 1e-6 or True:
            if own > 0:
                rec(('az own err * speed / u(|p|+|p-A|)', e.band, e.thin, near), abs(az-aze)*spe/(U*own), e.desc + f" t={float(tt)}")
            if rb > 0:
                rec(('|az(P(t))-t|*speed / (u*readback_length)', e.band, e.thin, near), abs(az-tt)*spe/(U*rb), e.desc + f" t={float(tt)}")
            ctx['azerr'] = abs(az-tt)*spe; ctx['near'] = near; ctx['tt'] = tt; ctx['rb'] = rb
        continue
    if t[1] == 'REACH':
        tt = ctx['tt']; reach = m(t[3])
        res = U*e.hi*(32*reach + abs(tt)) + U*8*ctx['rb']
        rec(('|az(P(t))-t|*speed / resolution(0,t)', e.band, e.thin, ctx['near']), ctx['azerr']/res, e.desc + f" t={float(tt)}")
        continue
    if t[1] == 'MAJOR':
        ph = m(t[7]); exact = -atan2(e.s0, e.c0)
        # the larger-semi vertex's parameter (mod pi), compare mod pi/2 since major may be v
        d = ph - exact
        r = min(abs(d - k*pi/2) for k in range(-4, 5))
        rec(('MajorFrame.phase off (-th0 mod quarter)', e.band), r, e.desc)
        continue
    if t[1] == 'SEMID':
        sa = v3(t, 2); sb = v3(t, 5); c = v3(t, 8)
        Uv = sc(e.u, e.a); Vv = sc(e.v, e.b)
        ea = add(sc(Uv, e.c0), sc(Vv, e.s0)); eb = sub(sc(Vv, e.c0), sc(Uv, e.s0))
        rec(('semi_diameters miss / u*hi', e.band), max(norm(sub(sa, ea)), norm(sub(sb, eb)))/(U*e.hi), e.desc)
        continue
    kind = t[1]
    if kind in ('H', 'SQ'):
        sub2 = t[4]
        tag = (kind, t[2], t[3])
        if sub2 == 'ARGS':
            ctx['o'] = v3(t, 5)
            if kind == 'H': ctx['n'] = v3(t, 8)
            else:
                w = v3(t, 8); ctx['w'] = None if norm(w) == 0 else w
            ctx['deg'] = 1 if kind == 'H' else 2
            ctx['noise'] = None; ctx['pending'] = []
            continue
        where = e.desc + f" {kind} {t[2]} {t[3]}"
        if sub2 == 'JET':
            tt = m(t[5]); ex = Fjet(kind, tt)
            for k in range(4):
                val = m(t[6+2*k]); err = m(t[7+2*k])
                d = abs(val - ex[k])
                if err > 0: rec((kind + f' jet[{k}] err/bound', e.band), d/err, where + f" t={float(tt)}")
                elif d > 0: rec((kind + f' jet[{k}] nonzero err with ZERO bound', e.band), mpf(1), where + f" t={float(tt)}")
        elif sub2 == 'HALF':
            t0 = m(t[5]); co = [m(x) for x in t[6:15]]
            ctx['pending'].append((t0, co))
        elif sub2 == 'RANGE':
            a0, b0, lo, hi = m(t[5]), m(t[6]), m(t[7]), m(t[8])
            width = hi - lo
            for i in range(0, 25):
                x = a0 + (b0-a0)*i/24
                F = Fjet(kind, x)[0]
                out = max(lo - F, F - hi, mpf(0))
                if out > 0: rec((kind + ' range_over ESCAPE / width', e.band), out/width if width > 0 else mpf(1e99), where + f" win=({float(a0)},{float(b0)})")
            rec((kind + ' range_over checked', e.band), mpf(1), '')
        elif sub2 == 'TURN':
            lo, hi, noise, terms = m(t[5]), m(t[6]), m(t[7]), m(t[8])
            for i in range(0, 64):
                x = -pi + 2*pi*i/64
                F = Fjet(kind, x)[0]
                out = max(lo - F, F - hi, mpf(0))
                if out > 0: rec((kind + ' range_over_turn ESCAPE / noise', e.band), out/noise, where)
            n_ = ctx['deg']
            for (t0, co) in ctx['pending']:
                for s in (mpf(0), mpf('1e-6'), mpf('0.01'), mpf('-0.3'), mpf(1)):
                    G = sum(co[k]*s**k for k in range(9))
                    ex = Fjet(kind, t0 + 2*atan(s))[0]*(1+s*s)**n_
                    rec((kind + ' half_angle err / noise()', e.band, 'anchor0' if t0 == 0 else 'anchor!=0'), abs(G-ex)/noise, where + f" t0={float(t0)} s={float(s)}")
            ctx['pending'] = []
        elif sub2 == 'EXT':
            lov, loe, hiv, hie, pp, qq = [m(x) for x in t[5:11]]
            o, n = ctx['o'], ctx['n']
            Uv = sc(e.u, e.a); Vv = sc(e.v, e.b)
            pe = dot(add(sc(Uv, e.c0), sc(Vv, e.s0)), n); qe = dot(sub(sc(Vv, e.c0), sc(Uv, e.s0)), n)
            h0 = dot(sub(e.A, o), n)
            amp = sqrt(pe*pe + qe*qe)
            elo, ehi = h0 - pe - amp, h0 - pe + amp
            rec(('H extremes_rounded err/bound', e.band), max(abs(lov-elo)/loe, abs(hiv-ehi)/hie), where)
            nn = norm(n)
            mp_ = (e.a*abs(e.c0) + e.b*abs(e.s0))*nn; mq_ = (e.b*abs(e.c0) + e.a*abs(e.s0))*nn
            rec(('H pair p err / (16u*mag)', e.band, f'n{t[2]}'), abs(pp-pe)/(16*U*mp_), where)
            rec(('H pair q err / (16u*mag)', e.band, f'n{t[2]}'), abs(qq-qe)/(16*U*mq_), where)
        elif sub2 == 'SPLIT':
            ctx['rest'] = m(t[6])
        elif sub2 == 'SPLIT1':
            tt, val, err = m(t[5]), m(t[6]), m(t[7])
            F = Fjet(kind, tt)[0]
            rec(('SQ split_second |F-first| / (rest+first.err)', e.band), abs(F-val)/(ctx['rest']+err), where + f" t={float(tt)}")
for k in sorted(worst, key=str):
    v, w = worst[k]
    print(f"{float(v):12.4g}  {k}  @ {w}")
