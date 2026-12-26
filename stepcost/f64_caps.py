"""Which searches do no interval arithmetic to speak of, and whether a
weighted count that adds symbolic operations, margins and allocations holds them.

f64_caps.py <timed> <counted> [least ms]
"""
import sys
from collections import defaultdict
import numpy as np
from read import t, wq
from units import joined, fit
least = float(sys.argv[3]) * 1e6 if len(sys.argv) > 3 else 1e5
qs, _ = joined(sys.argv[1], sys.argv[2], least)
g = [q for q in qs if q.kind == 'Q' and q.ns >= least and q.spent + q.cap > 0]
top = [q for q in g if q.outer]
C = lambda h, ks: np.array([[q.leaf.get(k, 0) for k in ks] for q in h], float)
SETS = {'interval': ['ival'], '+ symbolic': ['ival', 'sym'], '+ margins': ['ival', 'sym', 'decide'], '+ allocations': ['ival', 'sym', 'decide', 'alloc']}
w = np.array([float(q.w) for q in top]); ns = np.array([q.ns for q in top])
rates = {}
for n, ks in SETS.items():
    c = C(top, ks); ok = c.sum(1) > 0
    rates[n] = np.array([23.7]) if len(ks) == 1 else fit(c[ok], ns[ok], w[ok])
    print(n, dict(zip(ks, (f'{r:.3g} ns' for r in rates[n]))))
print('\ntime over what the count foretells: p10, p50, p90; share outside ten times either way')
by = defaultdict(list)
for q in top: by['ALL, under no other'].append(q)
for q in g: by[q.name].append(q)
for k, h in sorted(by.items(), key=lambda x: -sum(q.ns * q.w for q in x[1])):
    if len(h) < 5: continue
    v = np.array([float(q.w) for q in h]); n = np.array([q.ns for q in h])
    row = []
    for s, ks in SETS.items():
        x = n / np.maximum(C(h, ks) @ rates[s], 1.0)
        a, b, c = wq(x, v, (.1, .5, .9))
        row.append(f'{s}: {a:.2g} {b:.2g} {c:.2g} ({((x > 10) | (x < .1)) @ v / v.sum():.0%})')
    first = C(h, ['ival'])[:, 0] * 23.7
    print(f'{k:44.44s} {t(n @ v):>8s} n={int(v.sum()):<7d} interval share {min((first @ v) / (n @ v), 9):.0%} | ' + ' | '.join(row))
