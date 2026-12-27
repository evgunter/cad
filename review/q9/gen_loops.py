"""Draws loops with a smooth joint of an ellipse arc into an arc, a line or another
ellipse arc. usage: gen_loops.py <seed> <n> <eps> <out-prefix>"""
import sys, math, json, random
import numpy as np
from geo import Seg, TAU, hx, judge

rng = random.Random(int(sys.argv[1])); N = int(sys.argv[2]); eps = float(sys.argv[3]); prefix = sys.argv[4]
def logu(lo, hi): return math.exp(rng.uniform(math.log(lo), math.log(hi)))
def sgn(): return rng.choice([-1.0, 1.0])

def ell(V, alpha, su, sv, E0, s, w):
    """The ellipse arc that leaves V along alpha at phase E0, turning s, over w."""
    T = np.array([-su * math.sin(E0), sv * math.cos(E0)]) * s
    tilt = alpha - math.atan2(T[1], T[0])
    U = np.array([math.cos(tilt), math.sin(tilt)]); W = np.array([-U[1], U[0]])
    c = V - (su * math.cos(E0) * U + sv * math.sin(E0) * W)
    a = Seg('E', [V[0], V[1], 0, 0, c[0], c[1], tilt, su, sv, s * w])
    e = a.end('E')
    return Seg('E', [V[0], V[1], e[0], e[1], c[0], c[1], tilt, su, sv, s * w])

def bend(su, sv, E):
    return su * sv / (su ** 2 * math.sin(E) ** 2 + sv ** 2 * math.cos(E) ** 2) ** 1.5

def loop_ok(segs):
    n = len(segs); bad = []
    for i in range(n):
        for j in range(i + 1, n):
            sh = []
            if j == i + 1: sh.append(('E', 'S'))
            if i == 0 and j == n - 1: sh.append(('S', 'E'))
            w, _ = judge(segs[i], segs[j], sh, eps, n=900)
            if w: bad.append((i, j, w[0][0], w[0][1]))
    return bad

out, meta = [], []
tries = 0
while len(out) < N and tries < 40 * N:
    tries += 1
    su = logu(1e-2, 10.0); q = rng.choice([0.9, 0.75, 0.5, 0.25, 0.1, logu(1e-3, 1.0)])
    sv = su * q
    if rng.random() < 0.5: su, sv = sv, su
    P0 = np.array([rng.uniform(-1, 1), rng.uniform(-1, 1)]) * rng.choice([1.0, 1.0, 100.0])
    s = sgn(); w = rng.uniform(0.2, 2.6)
    E0 = rng.uniform(0, TAU)
    a = ell(P0, rng.uniform(0, TAU), su, sv, E0, s, w)
    V = a.end('E'); E1 = a.E0 + a.sw
    T = (-a.su * math.sin(E1) * a.U + a.sv * math.cos(E1) * a.V) * s
    alpha = math.atan2(T[1], T[0]); ka = bend(a.su, a.sv, E1)
    kind = rng.choice('LAAAEE')
    share = rng.choice([1.0, 1.0, 1 + sgn() * logu(1e-13, 1e-1), rng.uniform(0.3, 3.0)])
    way = rng.choice([1.0, 1.0, -1.0])
    what = {'kind': kind, 'share': share, 'way': way, 'q': min(su, sv) / max(su, sv), 'endr': 1 / ka}
    if kind == 'L':
        l = logu(1e-3, 2.0) * max(su, sv)
        e = V + l * np.array([math.cos(alpha), math.sin(alpha)])
        b = Seg('L', [V[0], V[1], e[0], e[1]])
    elif kind == 'A':
        r = 1 / (ka * share); sb = s * way
        n = np.array([-math.sin(alpha), math.cos(alpha)])
        c = V + r * sb * n
        wb = rng.choice([rng.uniform(0.05, 1.5), rng.uniform(1.5, 6.0), logu(1e-3, 0.1)])
        b = Seg('A', [V[0], V[1], 0, 0, c[0], c[1], r, sb * wb]); e = b.end('E')
        b = Seg('A', [V[0], V[1], e[0], e[1], c[0], c[1], r, sb * wb])
    else:
        Eb = rng.uniform(0, TAU); qb = rng.choice([0.9, 0.5, 0.1, logu(1e-3, 1.0)])
        k0 = bend(1.0, qb, Eb)
        size = k0 / (ka * share)
        wb = rng.choice([rng.uniform(0.05, 1.5), rng.uniform(1.5, 6.0)])
        b = ell(V, alpha, size, size * qb, Eb, s * way, wb)
    P2 = b.end('E')
    pts = np.vstack([a.pts(np.linspace(0, 1, 200)), b.pts(np.linspace(0, 1, 200))])
    cen = pts.mean(0); R = float(np.hypot(*(pts - cen).T).max()) * 3 + 1e-3
    ang = lambda p: math.atan2(p[1] - cen[1], p[0] - cen[0])
    best = None
    for turn in (1.0, -1.0):
        a2, a0 = ang(P2), ang(P0)
        d = ((a0 - a2) * turn) % TAU
        k = max(2, int(d / 1.0) + 1)
        ring = [cen + R * np.array([math.cos(a2 + turn * d * i / k), math.sin(a2 + turn * d * i / k)]) for i in range(k + 1)]
        chain = [P2] + ring + [P0]
        if any(np.hypot(*(chain[i + 1] - chain[i])) < 1e3 * eps for i in range(len(chain) - 1)): continue
        lines = [Seg('L', [chain[i][0], chain[i][1], chain[i + 1][0], chain[i + 1][1]]) for i in range(len(chain) - 1)]
        segs = [a, b] + lines
        bad = loop_ok(segs)
        if best is None or len(bad) < len(best[1]): best = (segs, bad)
        if not bad: break
    if best is None: continue
    segs, bad = best
    def words(sg):
        v = sg.v
        return sg.kind + ' ' + ' '.join(hx(x) for x in (v[0:2] + v[4:]))
    lid = f'l{len(out)}'
    out.append(lid + ' ' + ' '.join(words(sg) for sg in segs))
    what.update({'id': lid, 'bad': bad, 'segs': [[sg.kind, sg.v] for sg in segs]})
    meta.append(json.dumps(what))
open(prefix + '.loops', 'w').write('\n'.join(out) + '\n')
open(prefix + '.meta', 'w').write('\n'.join(meta) + '\n')
print(len(out), 'loops,', sum(1 for m in meta if json.loads(m)['bad']), 'that the oracle faults')
