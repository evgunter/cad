"""Draws reviewer q9's populations. usage: gen.py <seed> <n> <out-prefix>
Writes <prefix>.cases (for the Rust probe) and <prefix>.meta (one JSON a case)."""
import sys, math, json, random
import numpy as np
from geo import Seg, TAU

rng = random.Random(int(sys.argv[1])); N = int(sys.argv[2]); prefix = sys.argv[3]
EPS = [1e-6, 1e-9, 1.37e-12]

def logu(lo, hi): return math.exp(rng.uniform(math.log(lo), math.log(hi)))
def sgn(): return rng.choice([-1.0, 1.0])
def k_near():
    """A distance in tolerances, with weight at the band's edge."""
    x = rng.random()
    if x < 0.35: return rng.uniform(8.0, 13.0)
    if x < 0.5: return rng.uniform(9.9, 10.1)
    return logu(0.05, 1e4)

def leg(V, alpha, eps, kind=None, scale=None):
    """A segment that leaves V along the angle alpha."""
    kind = kind or rng.choice('LLAAAEE')
    d = np.array([math.cos(alpha), math.sin(alpha)]); n = np.array([-d[1], d[0]])
    if kind == 'L':
        l = scale or logu(30 * eps, 2.0)
        e = V + l * d
        return Seg('L', [V[0], V[1], e[0], e[1]])
    if kind == 'A':
        r = scale or logu(max(1e-4, 1e3 * eps), 1e2)
        s = sgn()
        c = V + r * s * n
        w = rng.choice([logu(1e-3, 1.0), rng.uniform(0.1, TAU - 0.05), TAU - logu(1e-9, 0.3), logu(30 * eps / r, 1.0) if 30 * eps / r < 1 else 0.5])
        w = min(w, TAU - 1e-9)
        a = Seg('A', [V[0], V[1], 0, 0, c[0], c[1], r, s * w])
        e = a.end('E'); a = Seg('A', [V[0], V[1], e[0], e[1], c[0], c[1], r, s * w])
        return a
    su = scale or logu(max(1e-3, 1e4 * eps), 1e1)
    sv = su * rng.choice([logu(1e-5, 1.0), logu(0.1, 1.0), rng.uniform(0.3, 1.0)])
    sv = max(sv, 50 * eps)
    if rng.random() < 0.5: su, sv = sv, su
    E0 = rng.choice([rng.uniform(0, TAU), rng.choice([0, math.pi / 2, math.pi, -math.pi / 2]) + sgn() * logu(1e-6, 0.3)])
    s = sgn()
    T = np.array([-su * math.sin(E0), sv * math.cos(E0)]) * s
    tilt = alpha - math.atan2(T[1], T[0])
    U = np.array([math.cos(tilt), math.sin(tilt)]); W = np.array([-U[1], U[0]])
    c = V - (su * math.cos(E0) * U + sv * math.sin(E0) * W)
    w = rng.choice([logu(1e-3, 1.0), rng.uniform(0.1, TAU - 0.05), TAU - logu(1e-9, 0.3)])
    w = min(w, TAU - 1e-9)
    a = Seg('E', [V[0], V[1], 0, 0, c[0], c[1], tilt, su, sv, s * w])
    e = a.end('E')
    return Seg('E', [V[0], V[1], e[0], e[1], c[0], c[1], tilt, su, sv, s * w])

def arc_through(V, Q, eps, stop):
    """A circle arc from V through Q, run `stop` of the way to Q (past it where > 1)."""
    ch = Q - V; L = float(np.hypot(*ch))
    if L < 30 * eps: return None
    r = L / 2 * rng.choice([1 + logu(1e-6, 1.0), logu(1.0, 1e3)])
    h = math.sqrt(max(r * r - L * L / 4, 0.0)); s = sgn()
    n = np.array([-ch[1], ch[0]]) / L
    c = V + ch / 2 + s * h * n
    a0 = math.atan2(*(V - c)[::-1]); a1 = math.atan2(*(Q - c)[::-1])
    turn = sgn()
    w = ((a1 - a0) * turn) % TAU
    w = min(w * stop, TAU - 1e-9)
    if w * r < 30 * eps: return None
    a = Seg('A', [V[0], V[1], 0, 0, c[0], c[1], r, turn * w])
    e = a.end('E')
    return Seg('A', [V[0], V[1], e[0], e[1], c[0], c[1], r, turn * w])

def line_to(V, Q, eps, stop):
    e = V + (Q - V) * stop
    if np.hypot(*(e - V)) < 30 * eps: return None
    return Seg('L', [V[0], V[1], e[0], e[1]])

def place():
    return np.array([0.0, 0.0]) if rng.random() < 0.7 else np.array([1000.0 * sgn(), 1000.0 * rng.uniform(-1, 1)])

def corner(eps):
    V = place(); alpha = rng.uniform(0, TAU)
    b = leg(V, alpha, eps)
    how = rng.random()
    tag = 'corner'
    if how < 0.45:
        x = rng.random()
        phi = (logu(1e-9, 1.0) if x < 0.3 else math.pi - logu(1e-9, 1.0) if x < 0.6 else rng.uniform(0, math.pi)) * sgn()
        back = leg(V, alpha + phi, eps)
        tag = 'corner-angle'
    else:
        # aimed: the other leg comes to k tolerances of a point of b
        s = rng.choice([1.0, rng.random(), logu(1e-6, 1.0)])
        Q = b.pts([s])[0]
        th = rng.uniform(0, TAU); k = k_near()
        Q = Q + k * eps * np.array([math.cos(th), math.sin(th)])
        stop = rng.choice([1.0, 1.0, rng.uniform(0.9, 1.0), rng.uniform(1.0, 1.5), 1 + logu(1e-9, 1e-2), 1 - logu(1e-9, 1e-2)])
        back = (arc_through if rng.random() < 0.7 else line_to)(V, Q, eps, stop)
        tag = 'corner-aimed'
        if back is None: return None
    a = back.reversed()
    return tag, 'ES', a, b

def apart(eps):
    V = place()
    b = leg(V, rng.uniform(0, TAU), eps)
    how = rng.random(); k = k_near(); th = rng.uniform(0, TAU)
    off = k * eps * np.array([math.cos(th), math.sin(th)])
    if how < 0.4:
        # an end of a beside a point of b
        s = rng.choice([0.0, 1.0, rng.random()])
        Q = b.pts([s])[0] + off
        a = leg(Q, rng.uniform(0, TAU), eps)
        tag = 'apart-end'
    elif how < 0.8 and b.kind != 'L':
        # nearly the same carrier, a little off, on from b's end or over it
        v = list(b.v)
        v[4] += off[0]; v[5] += off[1]
        if b.kind == 'A': v[6] += sgn() * k_near() * eps * rng.choice([0, 1])
        else:
            v[7] += sgn() * k_near() * eps * rng.choice([0, 1])
        t = Seg(b.kind, v)
        s0 = rng.choice([1.0 + logu(1e-9, 0.5), rng.random(), 1.0 + logu(1e-12, 1e-6)])
        p0 = t.pts([s0])[0]
        v[0:2] = [p0[0], p0[1]]
        v[-1] = rng.choice([1, 1, -1]) * b.v[-1] * rng.uniform(0.05, 1.0)
        t = Seg(b.kind, v); e = t.end('E'); v[2:4] = [e[0], e[1]]
        a = Seg(b.kind, v)
        tag = 'apart-twin'
    else:
        # a line or an arc beside b all along
        s = sorted([rng.random(), rng.random()])
        P = b.pts(s)
        nrm = np.array([-(P[1] - P[0])[1], (P[1] - P[0])[0]]); nl = np.hypot(*nrm)
        if nl < 30 * eps: return None
        P = P + k * eps * sgn() * nrm / nl
        a = Seg('L', [P[0][0], P[0][1], P[1][0], P[1][1]])
        tag = 'apart-beside'
    return tag, '-', a, b

def lens(eps):
    V = place(); alpha = rng.uniform(0, TAU)
    L = logu(1e3 * eps, 2.0)
    Q = V + L * np.array([math.cos(alpha), math.sin(alpha)])
    n = np.array([-math.sin(alpha), math.cos(alpha)])
    def bow(P0, P1, h):
        """An arc from P0 to P1 with sagitta h (signed, to the left of P0->P1)."""
        ch = P1 - P0; l = float(np.hypot(*ch))
        r = (l * l / 4 + h * h) / (2 * abs(h))
        nn = np.array([-ch[1], ch[0]]) / l
        c = P0 + ch / 2 + nn * (h - math.copysign(r, h))
        w = 2 * math.atan2(l / 2, r - abs(h))
        return Seg('A', [P0[0], P0[1], P1[0], P1[1], c[0], c[1], r, -math.copysign(w, h)])
    h1 = k_near() * eps * sgn()
    a = bow(V, Q, h1)
    if rng.random() < 0.5:
        b = Seg('L', [Q[0], Q[1], V[0], V[1]])
    else:
        h2 = rng.choice([k_near() * eps, logu(1e-6, 0.3) * L]) * sgn()
        b = bow(Q, V, h2)
    return 'lens', 'ES+SE', a, b

cases, meta = [], []
i = 0
while len(cases) < N:
    eps = EPS[i % 3]; i += 1
    made = rng.choice([corner, corner, corner, apart, apart, lens])(eps)
    if made is None: continue
    tag, shared, a, b = made
    ok = all(np.isfinite(s.v).all() for s in (a, b))
    if not ok: continue
    # an end named shared has to be shared
    cid = f'c{len(cases)}'
    cases.append(f'{cid} {__import__("geo").hx(eps)} {shared} {a.words()} {b.words()}')
    meta.append(json.dumps({'id': cid, 'eps': eps, 'tag': tag, 'shared': shared, 'a': [a.kind, a.v], 'b': [b.kind, b.v]}))
open(prefix + '.cases', 'w').write('\n'.join(cases) + '\n')
open(prefix + '.meta', 'w').write('\n'.join(meta) + '\n')
