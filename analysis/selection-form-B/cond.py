import gapform as g, breakers, random, math, collections, sys
from mpmath import mpf
u = 2.0 ** -53
def size(p):
    e = g.sub(p.c, p.o)
    if p.kind == 'LINE': e = g.sub(e, g.mul(p.d, g.dot(e, p.d)))
    return p.R + math.sqrt(g.dot(e, e)) + getattr(p, 'r2', 0.0)
def errs(p, rng, repose=True, n=12):
    s = g.Ctx(p, g.FA, repose); S = g.Ctx(p, g.MA)
    mm = g.minimize(p, budget=3000); out = []
    phis = [rng.uniform(0, 6.283) for _ in range(n)] + [mm['phi'] + d for d in (0.0, 1e-12, -1e-9, 1e-6, -1e-3)]
    for far in s.branches:
        for phi in phis:
            a = s.read(far, phi); b = S.read(far, mpf(phi))
            if a['D'] is None or b['D'] is None: continue
            Ha = abs(a['G1']) / a['C'] if a['C'] > 0 else 0.0; Hb = abs(b['G1']) / b['C'] if b['C'] > 0 else 0
            out.append((float(abs(a['D'] - b['D'])), float(abs(Ha - Hb)), float(abs(Ha - Hb) / Hb) if Hb > 0 else 0.0))
    return out
if __name__ == '__main__':
    rng = random.Random(5)
    P = breakers.gen(1e-12, 77, n_each=2)
    res = collections.defaultdict(list)
    for p in P:
        far = 'far1e+06' in p.tag and 'far 1e6' or ('far1000' in p.tag and 'far 1e3' or 'near')
        sz = size(p)
        for rp in (True, False):
            for d, h, hr in errs(p, rng, rp):
                res[(p.kind, far, 'reposed' if rp else 'world coords')].append((d / (u * sz), h / (u * sz), d, h, hr, h / (u * sz) if hr > 1e-9 else 0.0))
    for k in sorted(res):
        v = res[k]; dd = sorted(x[0] for x in v); hh = sorted(x[1] for x in v)
        print(k, 'n', len(v), 'D err in u*size: median %.2g max %.3g | H err: median %.2g max %.3g | abs max D %.2g H %.2g m' % (dd[len(dd)//2], dd[-1], hh[len(hh)//2], hh[-1], max(x[2] for x in v), max(x[3] for x in v)), 'H rel err max %.2g; H abs err (in u*size) max where rel > 1e-9: %.3g' % (max(x[4] for x in v), max(x[5] for x in v)))
