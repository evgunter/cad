"""What the spread of a step is made of, one factor at a time.

regress.py <log dir, timed> [<log dir of a `step_ops` build>]

For a search: the spread of the time a step, and what is left of it (p90/p10
of the residual, and the share of the log's variance explained) once one
factor is taken away, each fitted alone as a power of the factor.
"""
import sys
import numpy as np
from read import load, t, wq
from units import joined, kind, weights

if len(sys.argv) > 2:
    qs, _ = joined(sys.argv[1], sys.argv[2])
else:
    from units import SEARCHES
    qs, _, _ = load(sys.argv[1], keep=SEARCHES)


def left(y, w):
    a, c = wq(y, w, (.1, .9))
    return np.exp(c - a)


def fit(X, y, w):
    X = np.column_stack([np.ones(len(y))] + X)
    s = np.sqrt(w)[:, None]
    b = np.linalg.lstsq(X * s, y * s[:, 0], rcond=None)[0]
    r = y - X @ b
    m = (w * y).sum() / w.sum()
    return r, 1 - (w * r * r).sum() / max((w * (y - m) ** 2).sum(), 1e-12), b


def lg(v):
    return [np.log(np.maximum(np.array(v, float), 1e-3))]


def flags(v):
    v = list(v)
    return [np.array([float(x == k) for x in v]) for k in sorted(set(v))[1:]]


under = {}
for q in qs:
    under.setdefault((q.file, q.parent), []).append(q)
FLOOR = {'offset_fit': 16, 'embedding': 64, 'volume.reading': 1, 'volume.refine': 1}
for name in ('offset_fit', 'embedding', 'volume.reading', 'face_flux', 'volume.refine'):
    g = [q for q in qs if q.name == name and q.spent >= FLOOR.get(name, 10_000)]
    if len(g) < 12:
        print(name, 'only', len(g)); continue
    y = np.log([q.ns / q.spent for q in g])
    w = weights(g)
    print(f'== {name}: {len(g)} questions, a step p90/p10 {left(y, w):.1f}, every test alike')
    F = {
        'the inner counted searches taken out': None,
        'the scalar': flags(q.scalar for q in g),
        'the kind of body or carrier': flags((kind(q), q.attrs.get('k', 0)) for q in g),
        'control points': lg([q.attrs.get('controls', 0) + 1 for q in g]),
        'steps spent (a set-up shared out)': lg([q.spent for q in g]),
        'memo hits a step': lg([(q.leaf['hit'] + 0.01) / q.spent for q in g]),
        'memo misses a step': lg([(q.leaf['miss'] + 0.01) / q.spent for q in g]),
        'margins a step': lg([(q.leaf['decide'] + 0.01) / q.spent for q in g]),
        'coefficients a step': lg([(q.leaf['coeff'] + 0.01) / q.spent for q in g]),
        'symbolic operations a step': lg([(q.leaf['sym'] + 0.01) / q.spent for q in g]),
    }
    if g[0].leaf.get('ival') is not None and any(q.leaf.get('alloc') for q in g):
        F['interval operations a step'] = lg([(q.leaf['ival'] + 0.01) / q.spent for q in g])
        F['allocations a step'] = lg([(q.leaf['alloc'] + 0.01) / q.spent for q in g])
        F['bytes allocated a step'] = lg([(q.leaf['bytes'] + 0.01) / q.spent for q in g])
    for what, X in F.items():
        if X is None:
            # The walk is the question's own, though it keeps the counter.
            inner = lambda q: q.counted if q.name != 'embedding' else sum(
                x.counted if x.name == 'embedding.walk' else x.ns if x.kind == 'Q' else x.counted
                for x in under.get((q.file, q.seq), ()))
            z = np.log([max(q.ns - inner(q), 1) / q.spent for q in g])
            print(f'   {what:40s} left {left(z, w):7.1f}')
        elif X and max(np.ptp(x) for x in X) > 0:
            r, r2, b = fit(X, y, w)
            power = f'  power {b[1]:.2f}' if len(X) == 1 and what.endswith(('step', 'points', 'out)')) else ''
            print(f'   {what:40s} left {left(r, w):7.1f}   explains {r2:4.0%}{power}')
