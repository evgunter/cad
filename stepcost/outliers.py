"""Where an interval operation is not the unit: the counted questions under no
other whose time for one is over ten times the median, by search and test.

outliers.py <timed> <counted> [least ms]
"""
import sys
from collections import defaultdict
from read import t, wq
from units import joined
least = float(sys.argv[3]) * 1e6 if len(sys.argv) > 3 else 1e6
qs, _ = joined(sys.argv[1], sys.argv[2], least)
g = [q for q in qs if q.kind == 'Q' and q.outer and q.ns >= least]
per = lambda q: q.ns / max(q.leaf['ival'], 1)
a, m, c = wq([per(q) for q in g], [q.w for q in g], (.1, .5, .9))
far = [q for q in g if per(q) > 10 * m]
T, N = sum(q.ns * q.w for q in g), sum(q.w for q in g)
print(f'median {t(m)}; over ten times it {sum(q.w for q in far)} of {N} questions, {t(sum(q.ns * q.w for q in far))} of {t(T)}; under a tenth {sum(q.w for q in g if per(q) < m / 10)}')
for f in (2, 3, 5, 10, 30, 100):
    print(f'  over {f} times: {sum(q.w for q in g if per(q) > f * m) / N:.2%} of the questions, {sum(q.ns * q.w for q in g if per(q) > f * m) / T:.2%} of the time')
by = defaultdict(list)
for q in far:
    by[(q.name, q.scalar)].append(q)
for k, h in sorted(by.items(), key=lambda x: -sum(q.ns * q.w for q in x[1]))[:20]:
    top = max(h, key=lambda q: q.ns)
    print(f'  {k}: {sum(q.w for q in h)}, {t(sum(q.ns * q.w for q in h))}; longest {t(top.ns)} at {t(per(top))}, {top.test}', {x: v for x, v in top.leaf.items() if v}, top.attrs)
for name in ('embedding', 'offset_fit', 'volume.reading', 'volume.refine'):
    h = sorted((q for q in qs if q.name == name and q.ns >= least), key=per)
    if h:
        print(name, 'ends:', *(f'{t(per(q))} {t(q.ns)} {q.test}' for q in (h[0], h[-1])), sep='\n     ')
