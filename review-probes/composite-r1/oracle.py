#!/usr/bin/env python3
"""Review lane r1: an exact-rational oracle for the ring composite's
brackets. Reads the dump of `composite::r1_probe_rows` (FX / RUN / CROSS
lines) and holds every bracket against the exact root of the residual
as `implicit_residual` writes it, on the model's own f64 data.

Independent of `enclosure_rows`: general de Boor over `fractions`, any
knot vector, any span."""
import sys, math
from fractions import Fraction as F

import os
ZERO = float(os.environ.get('R1_ZERO', '1e-9'))

def fr(x): return F(float(x))

class Fx:
    def __init__(s, parts):
        s.label = parts[1]
        k, o, a, R, r = parts[2].split(';')
        s.kind = k
        s.o = [fr(x) for x in o.split(',')]
        s.a = [fr(x) for x in a.split(',')]
        s.R, s.r = fr(R), fr(r)
        s.p = int(parts[3])
        s.U = [fr(x) for x in parts[4].split(',')]
        c = [fr(x) for x in parts[5].split(',')]
        s.w = [fr(x) for x in parts[6].split(',')]
        s.P = [c[i:i+3] for i in range(0, len(c), 3)]
        s.span = tuple(float(x) for x in parts[7].split(','))
        s.fat = float(parts[8])
        s.cf = [[float(x) for x in q] for q in s.P]
        s.wf = [float(x) for x in s.w]
        s.Uf = [float(x) for x in s.U]

    def hom(s, dz=F(0)):
        return [[P[0]*w, P[1]*w, (P[2]+dz)*w, w] for P, w in zip(s.P, s.w)]

    def point(s, t, dz=F(0)):
        """de Boor, exact, on the homogeneous net."""
        t = fr(t); p = s.p; U = s.U; n = len(s.P) - 1
        k = p
        while k < n and not (U[k] <= t < U[k+1]):
            k += 1
        if t >= U[n+1]: k = n
        d = [list(q) for q in s.hom(dz)[k-p:k+1]]
        for r in range(1, p+1):
            for j in range(p, r-1, -1):
                i = j + k - p
                den = U[i+p-r+1] - U[i]
                al = (t - U[i]) / den
                d[j] = [(1-al)*d[j-1][c] + al*d[j][c] for c in range(4)]
        x, y, z, w = d[p]
        return [x/w, y/w, z/w]

    def side(s, t, dz=F(0)):
        p = s.point(t, dz)
        q = [p[i]-s.o[i] for i in range(3)]
        h = sum(q[i]*s.a[i] for i in range(3))
        sg = lambda v: (v > 0) - (v < 0)
        if s.kind == 'plane': return sg(h)
        if s.kind == 'sphere': return sg(sum(x*x for x in q) - s.R*s.R)
        w = [q[i]-s.a[i]*h for i in range(3)]
        rho2 = sum(x*x for x in w)
        if s.kind == 'cylinder': return sg(rho2 - s.R*s.R)
        S = rho2 + h*h + s.R*s.R - s.r*s.r
        if S <= 0: return -1
        return sg(S*S - 4*s.R*s.R*rho2)

    def dist(s, t):
        p = [float(x) for x in s.point(t)]
        o = [float(x) for x in s.o]; a = [float(x) for x in s.a]
        q = [p[i]-o[i] for i in range(3)]
        h = sum(q[i]*a[i] for i in range(3))
        if s.kind == 'plane': return h
        if s.kind == 'sphere': return math.sqrt(sum(x*x for x in q)) - float(s.R)
        w = [q[i]-a[i]*h for i in range(3)]
        rho = math.sqrt(sum(x*x for x in w))
        if s.kind == 'cylinder': return rho - float(s.R)
        return math.sqrt((rho-float(s.R))**2 + h*h) - float(s.r)

    def sine(s, t):
        d = 1e-7 * (s.Uf[-1] - s.Uf[0])
        a, b = max(s.Uf[0], t - d), min(s.Uf[-1], t + d)
        arc = s.metres(a, b)
        return abs(s.dist(b) - s.dist(a)) / arc if arc > 0 else float('nan')

    def far(s):
        L = max(math.sqrt(sum(x*x for x in c)) for c in s.cf)
        L += math.sqrt(sum(float(x)**2 for x in s.o))
        if s.kind in ('cylinder', 'sphere'): L += float(s.R)
        if s.kind == 'torus': L += float(s.R) + float(s.r)
        return L

    def pf(s, t):
        return [float(x) for x in s.point(t)]

    def metres(s, a, b):
        if a == b: return 0.0
        pa, pb = s.point(a), s.point(b)
        return math.sqrt(float(sum((x-y)**2 for x, y in zip(pa, pb))))

def ulps(a, b):
    """floats strictly stepped from a to b (signed)."""
    import struct
    def idx(x):
        i = struct.unpack('<q', struct.pack('<d', x))[0]
        return i if i >= 0 else -(i & 0x7fffffffffffffff)
    return idx(b) - idx(a)

def exact_bracket(fx, lo, hi, dz=F(0)):
    """adjacent floats (or one) about the exact sign change in [lo,hi]."""
    sl, sh = fx.side(lo, dz), fx.side(hi, dz)
    if sl == 0: return (lo, lo)
    if sh == 0: return (hi, hi)
    assert sl != sh
    while True:
        c = 0.5*(lo+hi)
        if not (lo < c < hi): return (lo, hi)
        sc = fx.side(c, dz)
        if sc == 0: return (c, c)
        if sc == sl: lo = c
        else: hi = c

def nearest_root(fx, lo, hi, dz=F(0)):
    """the exact root nearest a bracket that does not hold it: widen."""
    t0, t1 = fx.Uf[0], fx.Uf[-1]
    step = max(abs(lo), abs(hi), 1e-300) * 2.0**-50
    a, b = lo, hi
    for _ in range(200):
        a = max(t0, a - step); b = min(t1, b + step)
        sa, sb = fx.side(a, dz), fx.side(b, dz)
        if fx.side(lo, dz) != sa: return exact_bracket(fx, a, lo, dz)
        if fx.side(hi, dz) != sb: return exact_bracket(fx, hi, b, dz)
        step *= 2
    return None

def check(fx, scalar, roots, out):
    for r in roots:
        tlo, thi, a0, a1, b0, b1 = [float(x) for x in r[:6]]
        crosses = r[6] == 'true'
        length = float(r[7])
        if not crosses:
            out.append(f"  {scalar}: END meeting at {a0!r} (span {fx.span}) side={fx.side(a0)}")
            continue
        chord = fx.metres(a0, b1)
        if length < chord * (1 - 1e-9):
            out.append(f"  {scalar}: REACH {length!r} is under the chord {chord!r} of its own bracket   <<<REACH")
        if scalar in ('f64', 'dual'):
            lo, hi = a0, b0
            n = ulps(lo, hi)
            sl, sh = fx.side(lo), fx.side(hi)
            held = sl*sh <= 0
            miss = ''
            if not held:
                e = nearest_root(fx, lo, hi)
                if e is None: miss = ' NO ROOT NEAR'
                else:
                    d = ulps(hi, e[0]) if e[0] >= hi else ulps(e[1], lo)
                    m = fx.metres(hi if e[0] >= hi else lo, e[0] if e[0] >= hi else e[1])
                    miss = f" miss={d} floats = {m/ZERO:.3g} bands"
            closing = r[8] if len(r) > 8 else 'steep'
            U = 2.0**-53
            extra = ''
            flag = ''
            if closing in ('band', 'joined'):
                if not held: flag = '   <<<SHALLOWMISS' if closing == 'band' else '   <<<JOINEDMISS'
                extra = f" band width={fx.metres(lo, hi)/ZERO:.3g} bands"
            else:
                if n > 1: flag = '   <<<NOTADJACENT'
                e = exact_bracket(fx, lo, hi) if held else nearest_root(fx, lo, hi)
                if e is not None:
                    m_m = 0.0 if held else fx.metres(hi if e[0] >= hi else lo, e[0] if e[0] >= hi else e[1])
                    sn = fx.sine(e[0]); L = fx.far()
                    ratio = m_m * sn / (U * L) if L > 0 else float('nan')
                    extra = f" L={L:.4g} s={sn:.3g} L/s={L/sn:.3g} ratio={ratio:.3g}"
                    if ratio > 16: flag += '   <<<STEEP16'
            out.append(f"  {scalar}: {closing} [{lo!r},{hi!r}] floats_apart={n} exact signs ({sl},{sh}) held={held}{miss} reach={length:.3g}{extra}{flag}")
        else:
            dzs = [F(0)] if fx.fat == 0 else [fr(-fx.fat), fr(fx.fat)]
            outer = all(fx.side(a0, dz)*fx.side(b1, dz) <= 0 for dz in dzs)
            # the walk's own claim: every member's side is proved at the
            # whole of each end, so the change lies between the inner ends
            inner = True
            for dz in dzs:
                s_out = fx.side(a0, dz)
                if a1 <= b0:
                    inner &= fx.side(a1, dz) in (s_out, 0) and fx.side(b0, dz) in (-s_out, 0)
            width = fx.metres(a0, b1)/ZERO
            overlap = a1 > b0
            flag = '' if (outer and inner) else '   <<<'
            out.append(f"  interval: lo=[{a0!r},{a1!r}] hi=[{b0!r},{b1!r}] hull_holds_all_members={outer} inner_ends_proved={inner} ends_overlap={overlap} width={width:.3g} bands end_width_floats=({ulps(a0,a1)},{ulps(b0,b1)}) cand=[{tlo!r},{thi!r}] reach={length:.3g}{flag}")

def main(path, verbose):
    fxs = {}; order = []
    runs = {}; crosses = {}; dualdiff = []
    for line in open(path):
        line = line.rstrip('\n')
        i = line.find('FX|');  j = line.find('RUN|'); k = line.find('CROSS|'); d = line.find('DUALDIFF|')
        if i == 0:
            p = line.split('|'); fxs[p[1]] = Fx(p); order.append(p[1])
        elif j == 0:
            p = line.split('|')
            roots = [x[5:].split(',') for x in p[3].split(';') if x.startswith('root:')]
            wins = [x[7:] for x in p[4].split(';') if x.startswith('window:')]
            runs[(p[1], p[2])] = (roots, wins)
        elif k == 0:
            p = line.split('|', 3); crosses[(p[1], p[2])] = p[3]
        elif d == 0:
            dualdiff.append(line)
    bad = 0
    for label in order:
        fx = fxs[label]
        out = []
        s0, s1 = fx.side(fx.span[0]), fx.side(fx.span[1])
        exp = None
        if s0*s1 < 0:
            e = exact_bracket(fx, fx.span[0], fx.span[1])
            exp = e
            d0 = fx.metres(fx.span[0], e[0])/ZERO; d1 = fx.metres(e[1], fx.span[1])/ZERO
            out.append(f"  exact: span-end sides ({s0},{s1}); a root at [{e[0]!r},{e[1]!r}], {d0:.4g} bands from start, {d1:.4g} from stop")
        else:
            out.append(f"  exact: span-end sides ({s0},{s1}): even count of sign changes")
        for scalar in ('f64', 'interval', 'dual'):
            roots, wins = runs.get((label, scalar), ([], ['<no run>']))
            check(fx, scalar, roots, out)
            if not roots: out.append(f"  {scalar}: no root")
            for w in wins: out.append(f"  {scalar}: WINDOW {w[:230]}")
            out.append(f"  {scalar}: cross -> {crosses.get((label, scalar), '?')[:330]}")
        # The span's own reading of the exact root, where it is definite
        # (K = 10): inside past the escalation of both ends, or no change
        # of sign on the span at all.
        # A root the span holds, read by no meeting and held by no window.
        for scalar in ('f64', 'interval'):
            got = crosses.get((label, scalar), '')
            roots, wins = runs.get((label, scalar), ([], []))
            if exp is not None and not roots:
                inside = False
                for w in wins:
                    try:
                        a, b = [float(x) for x in w.split(',')[:2]]
                        inside |= a <= exp[0] and exp[1] <= b
                    except ValueError: pass
                if not inside:
                    out.append(f"  {scalar}: the exact root {exp} is in no window and no meeting   <<<LOSTROOT")
        for scalar in ('f64', 'interval'):
            got = crosses.get((label, scalar), '')
            if 'refusal' in got or not got: continue
            n_in = got.count('meeting:Inside')
            if exp is not None and min(d0, d1) > 10.5 and n_in == 0:
                out.append(f"  ANSWER {scalar}: the exact root is {min(d0,d1):.3g} bands inside the span; read: {got[:120]}   <<<ANSWER")
            if exp is None and n_in % 2 == 1:
                out.append(f"  ANSWER {scalar}: no exact change of sign on the span; read: {got[:120]}   <<<ANSWER")
        txt = '\n'.join(out)
        if verbose or '<<<' in txt:
            print(label); print(txt)
        bad += txt.count('<<<')
    for d in dualdiff: print(d[:400])
    print(f"fixtures={len(order)} flagged={bad} dualdiffs={len(dualdiff)}")

if __name__ == '__main__':
    main(sys.argv[1], '-v' in sys.argv)
