"""Fold poses: a spine slid along `mv` until two critical points of D meet (G' = G'' = 0 at one angle)."""
import breakers as b, gapform as g, ref, run, random, math, copy, sys, pickle, collections, multiprocessing as mp_
def fold(P, mv, far, rng):
    def at(t):
        Q = copy.copy(P); Q.o = g.add(P.o, g.mul(mv, t)); return Q
    def g2root(t, phi0):
        s = g.Ctx(at(t), g.FA); phi = phi0
        for _ in range(60):
            r = s.read(far, phi)
            if r['D'] is None: return None
            h = 1e-6; r2 = s.read(far, phi + h)
            if r2['D'] is None or r2['G2'] == r['G2']: return None
            step = r['G2'] * h / (r2['G2'] - r['G2'])
            if abs(step) > 0.5: return None
            phi -= step
            if abs(step) < 1e-15: break
        return phi
    def h(t, phi0):
        phi = g2root(t, phi0)
        if phi is None: return None, None
        return g.Ctx(at(t), g.FA).read(far, phi)['G1'], phi
    for _ in range(40):
        phi = rng.uniform(0, 6.283); t0, t1 = 0.0, 1e-3 * P.R
        h0, p0 = h(t0, phi)
        if h0 is None: continue
        ok = True
        for _ in range(80):
            h1, p1 = h(t1, p0)
            if h1 is None or h1 == h0: ok = False; break
            t2 = t1 - h1 * (t1 - t0) / (h1 - h0)
            if abs(t2) > 5 * P.R: ok = False; break
            t0, h0, t1, p0 = t1, h1, t2, p1
            if abs(t1 - t0) < 1e-15 * P.R: break
        if not ok: continue
        hf, pf = h(t1, p0)
        if hf is None: continue
        r = g.Ctx(at(t1), g.FA).read(far, pf)
        if abs(r['G1']) / r['C'] < 1e-13 * P.R and r['D'] > 0.02 * P.R:
            return at, t1, pf
    return None
def level_at(Q, far, phif):
    s_ = g.Ctx(Q, g.FA); a, c = phif - 1e-3, phif + 1e-3; gr = (math.sqrt(5) - 1) / 2
    for _ in range(80):
        c1, c2 = c - gr * (c - a), a + gr * (c - a)
        r1, r2 = s_.read(far, c1), s_.read(far, c2)
        if r1['D'] is None or r2['D'] is None: break
        if abs(r1['G1']) < abs(r2['G1']): c = c2
        else: a = c1
    r_ = s_.read(far, (a + c) / 2); return r_['D'], abs(r_['G1']) / r_['C']
DT = (0.0, 1e-13, -1e-13, 1e-12, -1e-12, 1e-11, -1e-11, 1e-10, -1e-10, 1e-9, -1e-9, 1e-7, -1e-7, 1e-5, -1e-5)
def gen(eps, seed, n=8):
    rng = random.Random(seed); out = []
    for kind in ('LINE', 'CIRCLE', 'CONE'):
        got = 0
        for _ in range(200):
            if got >= n: break
            P = b.random_pose(kind, rng, eps); mv = b.unit([rng.gauss(0, 1) for _ in range(3)])
            far = rng.random() < 0.5 and kind != 'LINE'
            f = fold(P, mv, far, rng)
            if f is None: continue
            got += 1; at, t, pf = f
            for dt in DT:
                Q = at(t + dt); v, hmin = level_at(Q, far, pf)
                for k in (0.0, 0.5, 3.0, 30.0):
                    Z = b.with_levels(Q, v, k, 0, rng); Z.tag = 'fold dt=%g k=%g' % (dt, k); Z.dt = dt; Z.k = k; Z.hmin = hmin; Z.fid = (seed, kind, got)
                    out.append(Z)
    return out
def genone(a): return gen(*a)
def one(p):
    r = run.one(p); r['tag'] = p.tag; return r
if __name__ == '__main__':
    eps = float(sys.argv[1])
    with mp_.Pool(4) as pool:
        P = sum(pool.map(genone, [(eps, s, 6) for s in (21, 22, 23, 24)]), [])
        print('poses', len(P), flush=True)
        rows = pool.map(one, P, chunksize=8)
    pickle.dump(rows, open('fold_%g.pkl' % eps, 'wb'))
    run.judge(rows)
    c = collections.Counter()
    for r in rows:
        p = r['p']; gp = r['gap']; truth = 'Z' if gp <= p.zero else ('T' if gp >= p.esc else 'band')
        c[(p.kind, 'k=%g' % p.k, '|dt|=%g' % abs(p.dt), 'crit-value truth ' + truth, 'new ' + r['v'])] += 1
    for k in sorted(c): print(k, c[k])
