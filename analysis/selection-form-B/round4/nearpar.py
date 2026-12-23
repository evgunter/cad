"""Near-parallel double roots: the core runs almost along the partner (a line, or a circle), off it by
`off` along the core's axis, tilted by 1e-13..1e-3; the partner slid along the core's radius until two
critical points of D meet. Then the level set k eps off the fold's value, and the partner slid on by dt."""
import gapform as g, breakers as b, folds, ref, run, random, math, copy, sys, pickle, multiprocessing as mp_
import numpy as np
class Near:
    def __init__(s, rng): s.rng = rng
    def uniform(s, a, b): return s.rng.gauss(0, 1) * 10 ** s.rng.uniform(-6, -1)
DT = (0.0, 1e-13, -1e-13, 1e-11, -1e-11, 1e-9, -1e-9, 1e-7, -1e-7)
def gen(args):
    eps, seed, n = args; rng = random.Random(seed); out = []
    for kind in ('LINE', 'CIRCLE'):
        got = 0
        for _ in range(400):
            if got >= n: break
            R = 10 ** rng.uniform(-1.3, 2); off = R * 10 ** rng.uniform(-6, 0) * rng.choice((-1, 1))
            tl = lambda: rng.choice((-1, 1)) * 10 ** rng.uniform(-13, -3)
            Q, _ = np.linalg.qr(np.array([[rng.gauss(0, 1) for _ in range(3)] for _ in range(3)]))
            sh = np.array(b.unit([rng.gauss(0, 1) for _ in range(3)])) * (10 ** rng.uniform(0, 2.7) if rng.random() < 0.4 else 0.0)
            x, y, z = np.eye(3)
            t = y + tl() * x + tl() * z; t /= np.linalg.norm(t)
            at = R * x + off * z + x * R * rng.gauss(0, 1) * 1e-3
            W = lambda v: tuple(float(c) for c in Q @ v)
            if kind == 'LINE':
                o = at + t * R * rng.uniform(-2, 2); d = t; r2 = None
            else:
                w = rng.choice((x, z, np.array(b.unit([rng.gauss(0, 1) for _ in range(3)]))))
                nin = w - t * (w @ t); nin /= np.linalg.norm(nin); r2 = R * 10 ** rng.uniform(-0.7, 0.7)
                o = at + nin * r2; d = np.cross(t, nin)
            P = g.Pose(c=W(sh) if False else tuple(float(c) for c in sh), a=W(z), u=W(x), R=R, kind=kind,
                       o=tuple(float(c) for c in (Q @ o + sh)), d=W(d), ra=0.3 * R, rb=0.2 * R, zero=eps, esc=10 * eps, today='?')
            if r2 is not None: P.r2 = r2
            f = folds.fold(P, W(x), False, Near(rng))
            if f is None: continue
            atf, tf, pf = f
            if abs(tf) > 0.05 * R: continue
            got += 1
            for dt in DT:
                Z0 = atf(tf + dt); v, hmin = folds.level_at(Z0, False, pf)
                for k in (0.0, 0.5, 3.0, 30.0):
                    Z = b.with_levels(Z0, v, k, 0, rng); Z.tag = 'near-parallel fold dt=%g k=%g off/R=%.1e' % (dt, k, off / R); Z.dt = dt; Z.k = k; Z.fid = (seed, kind, got)
                    out.append(Z)
    return out
def one(p):
    r = run.one(p); r['tag'] = p.tag; return r
if __name__ == '__main__':
    eps = float(sys.argv[1])
    with mp_.Pool(4) as pool:
        P = sum(pool.map(gen, [(eps, s, 5) for s in (31, 32, 33, 34)]), [])
        print('poses', len(P), flush=True)
        rows = pool.map(one, P, chunksize=8)
    pickle.dump(rows, open('np_%g.pkl' % eps, 'wb'))
    run.judge(rows)
