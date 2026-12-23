"""A cone with the core near its axis: the core passes within `miss` of the axis (1e-13..1e-2 of R),
at a station off the apex; a level set k eps off each critical value that is a usable tube radius."""
import gapform as g, breakers as b, ref, run, random, math, sys, pickle, copy, multiprocessing as mp_
KS = (0.0, 0.5, -0.5, 3.0, -3.0, 12.0, -12.0, 30.0, -30.0, 100.0)
def gen(args):
    eps, seed, n = args; rng = random.Random(seed); out = []
    for _ in range(n):
        R = 10 ** rng.uniform(-1, 2); al = rng.choice([0.03, 0.3, 0.8, 1.4, rng.uniform(0.05, 1.5)])
        d = b.unit([rng.gauss(0, 1) for _ in range(3)])
        # the core: centre 0, axis z; its point at angle th; the cone's axis passes `miss` from it
        th = rng.uniform(0, 6.283); pt = (R * math.cos(th), R * math.sin(th), 0.0)
        w = b.unit(g.cross(d, [rng.gauss(0, 1) for _ in range(3)]))
        miss = R * 10 ** rng.uniform(-13, -2) * (0 if rng.random() < 0.1 else 1)
        back = R * 10 ** rng.uniform(-1.5, 0.7) * rng.choice((-1, 1))      # the apex's station from that point
        o = g.sub(g.add(pt, g.mul(w, miss)), g.mul(d, back))
        sh = g.mul(b.unit([rng.gauss(0, 1) for _ in range(3)]), rng.choice((0.0, 0.0, 30.0, 1e3)))
        P = g.Pose(c=tuple(sh), a=(0.0, 0.0, 1.0), u=(1.0, 0.0, 0.0), R=R, kind='CONE', o=tuple(g.add(o, sh)), d=tuple(d), ra=0.3 * R, rb=0.0, zero=eps, esc=10 * eps, today='?')
        P.cs, P.sn = math.cos(al), math.sin(al)
        try: r = ref.reference(P)
        except Exception: continue
        vals = sorted(set(v for v in r['vals'] if 0.02 * R < v < 0.9 * R))
        for v in vals[:6]:
            for k in rng.sample(KS, 5):
                Z = b.with_levels(P, v, k, 0, rng); Z.tag = 'cone, core %.0e R off the axis, level %g eps off a critical value' % (miss / R, k); out.append(Z)
    return out
def one(p):
    r = run.one(p); r['tag'] = p.tag; return r
if __name__ == '__main__':
    eps = float(sys.argv[1])
    with mp_.Pool(4) as pool:
        P = sum(pool.map(gen, [(eps, s, 14) for s in (41, 42, 43, 44)]), [])
        print('poses', len(P), flush=True)
        rows = pool.map(one, P, chunksize=8)
    pickle.dump(rows, open('cone_%g.pkl' % eps, 'wb'))
