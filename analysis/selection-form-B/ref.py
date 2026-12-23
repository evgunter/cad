"""Reference for the gap: critical values of D (gap*) and the banded reading m*,
candidates located in f64 on a grid (refined at kinks), the near-band ones
re-solved and evaluated at 60 digits."""
import math
import gapform as g
from mpmath import mp, mpf

def bis(f, a, b, fa, n=70):
    for _ in range(n):
        m = (a + b) / 2
        if m == a or m == b: break
        fm = f(m)
        if (fm > 0) == (fa > 0): a, fa = m, fm
        else: b = m
    return (a + b) / 2

def grid(P, s, N=4096):
    pts = [2 * math.pi * k / N for k in range(N + 1)]
    if P.kind != 'LINE':
        rho = [s.read(False, p)['rho'] for p in pts]
        extra = []
        for i in range(N):
            if rho[i] <= rho[i - 1] and rho[i] <= rho[(i + 1) % N]:
                # golden-section the axis distance, then a geometric fan about it
                a, b = pts[i] - 2 * math.pi / N, pts[i] + 2 * math.pi / N
                gr = (math.sqrt(5) - 1) / 2
                for _ in range(90):
                    c1, c2 = b - gr * (b - a), a + gr * (b - a)
                    if s.read(False, c1)['rho'] < s.read(False, c2)['rho']: b = c2
                    else: a = c1
                p0 = (a + b) / 2; r0 = s.read(False, p0)['rho']
                if r0 < 0.2 * P.R:
                    h = max(r0 / P.R, 1e-15) / 16
                    while h < 4 * math.pi / N:
                        extra += [p0 - h, p0 + h]; h *= 1.25
                    extra.append(p0)
        pts = sorted(set(pts + extra))
    return pts

def reference(P, dps_eval=True):
    """-> dict(gap=min |crit value - L|, m=banded reading, phi_m=..., dmin=least D)"""
    s = g.Ctx(P, g.FA); S = g.Ctx(P, g.MA)
    pts = grid(P, s)
    out = dict(gap=float('inf'), m=float('inf'), dmin=float('inf'), vals=[], crit=[])
    Ls = [float(x) for x in s.levels]
    for far in s.branches:
        rd = lambda p: s.read(far, p)
        R = [rd(p) for p in pts]
        cands = []   # (phi, kind)
        fns = {'G1': lambda r: r['G1'], 'G2': lambda r: r['G2']}
        for i, L in enumerate(Ls): fns['L%d' % i] = (lambda L: lambda r: r['D'] - L)(L)
        for name, fn in fns.items():
            vals = [fn(r) if r['D'] is not None else 0.0 for r in R]
            for i in range(len(pts) - 1):
                if vals[i] == 0 and R[i]['D'] is not None: cands.append((pts[i], name)); continue
                if vals[i + 1] == 0: continue
                if (vals[i] > 0) != (vals[i + 1] > 0):
                    f = lambda p: (lambda r: fn(r) if r['D'] is not None else 0.0)(rd(p))
                    cands.append((bis(f, pts[i], pts[i + 1], vals[i]), name))
            # the seam: the turn's last grid point is the float 2*pi, a hair short of the first
            if vals[0] != 0 and vals[-1] != 0 and (vals[0] > 0) != (vals[-1] > 0): cands.append((0.0, name))
        # a pair of critical points closer than the grid: G'' vanishes between them, so fan out from
        # each root of G'' and bracket G' there
        for phi2, name in list(cands):
            if name != 'G2': continue
            f = lambda p: (lambda r: r['G1'] if r['D'] is not None else 0.0)(rd(p))
            f0 = f(phi2)
            for sgn in (1, -1):
                h = 1e-13; prev, fp = phi2, f0
                while h < 4e-3:
                    q = phi2 + sgn * h; fq = f(q)
                    if fq != 0 and fp != 0 and (fq > 0) != (fp > 0):
                        cands.append((bis(f, prev, q, fp), 'G1')); break
                    prev, fp = q, fq; h *= 1.6
            if f0 == 0: cands.append((phi2, 'G1'))
        # kink / grid minima of D as critical-value candidates too
        for i in range(1, len(pts) - 1):
            if R[i]['D'] is not None and R[i - 1]['D'] is not None and R[i + 1]['D'] is not None:
              for sg in (1, -1):
                if sg * R[i]['D'] <= sg * R[i - 1]['D'] and sg * R[i]['D'] <= sg * R[i + 1]['D']:
                    a, b = pts[i - 1], pts[i + 1]; gr = (math.sqrt(5) - 1) / 2
                    for _ in range(90):
                        c1, c2 = b - gr * (b - a), a + gr * (b - a)
                        d1, d2 = rd(c1)['D'], rd(c2)['D']
                        if d1 is None or d2 is None: break
                        if sg * d1 < sg * d2: b = c2
                        else: a = c1
                    cands.append(((a + b) / 2, 'Dmin'))
        if R[0]['D'] is not None and R[1]['D'] is not None and R[-2]['D'] is not None:
            for sg in (1, -1):
                if sg * R[0]['D'] <= sg * R[1]['D'] and sg * R[0]['D'] <= sg * R[-2]['D']:
                    # an extremum by the seam: search it across angle 0
                    a, b = pts[-2] - 2 * math.pi, pts[1]; gr = (math.sqrt(5) - 1) / 2
                    for _ in range(90):
                        c1, c2 = b - gr * (b - a), a + gr * (b - a)
                        d1, d2 = rd(c1)['D'], rd(c2)['D']
                        if d1 is None or d2 is None: break
                        if sg * d1 < sg * d2: b = c2
                        else: a = c1
                    cands.append(((a + b) / 2, 'Dmin'))
        cands.sort()
        # critical values
        for phi, name in cands:
            if name in ('G1', 'Dmin'):
                D = S.read(far, mpf(phi))['D']
                if D is None: continue
                if name == 'Dmin':
                    # an extremum found by search must be one: lower (or higher) than both sides
                    ok = False
                    for h in (1e-10, 1e-7, 1e-5):
                        a_, b_ = S.read(far, mpf(phi) - h)['D'], S.read(far, mpf(phi) + h)['D']
                        if a_ is None or b_ is None: continue
                        if (D <= a_ and D <= b_) or (D >= a_ and D >= b_): ok = True
                    if not ok: continue
                out['vals'].append(float(D)); out['crit'].append((far, phi, name))
                out['dmin'] = min(out['dmin'], D)
                for L in S.levels: out['gap'] = min(out['gap'], abs(D - L))
    return out
