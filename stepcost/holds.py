"""Whether a unit holds over every question, those with none of it included.

holds.py <timed> <counted> [least ms]
A question with none of the unit counts as one of it.
"""
import sys
import numpy as np
from read import t, wq
from units import joined, fit
least = float(sys.argv[3]) if len(sys.argv) > 3 else 1
qs, lost = joined(sys.argv[1], sys.argv[2], least * 1e6)
g = [q for q in qs if q.kind == 'Q' and q.outer and q.ns >= least * 1e6 and q.spent + q.cap > 0]
w, ns = np.array([float(q.w) for q in g]), np.array([q.ns for q in g])
C = lambda ks: np.array([[q.leaf.get(k, 0) for k in ks] for q in g], float)
tests = sorted({q.test for q in g})
half = np.array([tests.index(q.test) % 2 for q in g])
print(f'{len(g)} questions of {least} ms and more, {t(ns @ w)}, {lost} not joined; with no interval operation {w[C(["ival"])[:, 0] == 0].sum() / w.sum():.1%} of them, {(ns * w)[C(["ival"])[:, 0] == 0].sum() / (ns @ w):.2%} of the time')
for name, ks in (('interval', ['ival']), ('+ margins', ['ival', 'decide']), ('+ margins, symbolic', ['ival', 'decide', 'sym']), ('+ allocations', ['ival', 'decide', 'sym', 'alloc'])):
    c = C(ks)
    p = np.zeros(len(g))
    for h in (0, 1):  # rates from one half of the tests, read on the other
        a = (half == h) & (c.sum(1) > 0)
        r = np.array([(ns[a] @ w[a]) / (c[a, 0] @ w[a])]) if len(ks) == 1 else fit(c[a], ns[a], w[a])
        p[half != h] = np.maximum(c[half != h] @ r, r.min())
    x = ns / p
    lo, mid, hi = wq(x, w, (.1, .5, .9))
    far = (x > 10 * mid) | (x < mid / 10)
    print(f'  {name:22s} p10 {lo:.3g} p50 {mid:.3g} p90 {hi:.3g}: p90/p10 {hi / lo:.3g}; outside ten times {w[far].sum() / w.sum():.1%} of the questions, {(ns * w)[far].sum() / (ns @ w):.2%} of the time')
