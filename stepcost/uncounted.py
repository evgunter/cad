"""The time under no counted question, by the door that it lies in.

uncounted.py <log dir> ...   (from the `S` lines, which hold every frame)
"""
import sys
from collections import defaultdict
from read import load, t

own, n, total, counted = defaultdict(float), defaultdict(float), 0.0, 0.0
kind = {}
for d in sys.argv[1:]:
    qs, sums, files = load(d)
    for q in qs:
        kind[q.name] = q.kind
        if q.depth == 0:
            total += q.ns * q.w
            counted += (q.ns if q.kind == 'Q' else q.counted) * q.w
    for (name, scalar), (k, ns, child, spent) in sums.items():
        own[name] += ns - child
        n[name] += k
print(f'in a frame {t(total)}, of it under a counter {counted / max(total, 1):.1%}')
for name, x in sorted(own.items(), key=lambda x: -x[1])[:40]:
    print(f'{t(x):>9s} {x / max(total, 1):6.1%}  {"counted" if kind.get(name) == "Q" else "door   "}  {name}  ({n[name]:.0f})')
