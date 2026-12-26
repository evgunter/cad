"""The same three searches, only the questions that spent enough for a cap to
matter, and the same time over three other counts.

spread.py <log dir>
"""
import sys
from collections import defaultdict
from read import load, t, wq

qs, sums, files = load(sys.argv[1])
by = defaultdict(list)
for q in qs:
    by[q.name].append(q)


def row(what, g, steps, ns=lambda q: q.ns):
    g = [q for q in g if steps(q) > 0]
    if len(g) < 3:
        print(f'{what}: only {len(g)}'); return
    x = [ns(q) / steps(q) for q in g]
    a, b, c = wq(x, [q.w for q in g], (.1, .5, .9))
    whole = sum(ns(q) * q.w for q in g) / sum(steps(q) * q.w for q in g)
    print(f'{what}: n={len(g)} p10 {t(a)} p50 {t(b)} p90 {t(c)} max {t(max(x))}  p90/p10 {c/a:.1f} max/p10 {max(x)/a:.0f} max/p50 {max(x)/b:.0f}  all together {t(whole)}')


spent = lambda q: q.spent
for name, floors in (('offset_fit', (1, 256, 2048)), ('embedding', (1, 64, 512, 4096)),
                     ('volume.reading', (1, 10_000, 100_000)), ('volume.refine', (1, 10_000)), ('face_flux', (1, 10_000, 100_000))):
    for f in floors:
        row(f'{name}, at least {f} steps', [q for q in by[name] if q.spent >= f], spent)
    big = floors[1]
    g = [q for q in by[name] if q.spent >= big]
    for sc in sorted({q.scalar for q in g}):
        row(f'   at {sc}', [q for q in g if q.scalar == sc], spent)
    for k in ('decide', 'spline', 'coeff'):
        row(f'   over {k}', g, lambda q: q.leaf[k])
r = by['offset_fit.measure']
row('offset certificate, a cell', r, lambda q: q.attrs.get('cells', 0))
row('embedding walk, a pair visited, 64 and more', [q for q in by['embedding.walk'] if q.attrs.get('visited', 0) >= 64], lambda q: q.attrs['visited'])
row('   less its nested searches', [q for q in by['embedding.walk'] if q.attrs.get('visited', 0) >= 64], lambda q: q.attrs['visited'], lambda q: q.ns - q.counted)
g = [q for q in by['embedding'] if q.spent >= 64]
g.sort(key=lambda q: q.ns / q.spent)
print('embedding, 64 steps and more, the ends:')
for q in g[:3] + g[-4:]:
    print('  ', t(q.ns / q.spent), q.spent, t(q.ns), q.scalar, q.end, q.test, q.attrs)
for n in ('volume.reading', 'face_flux', 'volume.refine'):
    g = sorted((q for q in by[n] if q.spent >= 10_000), key=lambda q: q.ns / q.spent)
    print(n, '10,000 units and more, the ends:')
    for q in g[:2] + g[-3:]:
        print('  ', t(q.ns / q.spent), q.spent, t(q.ns), q.scalar, q.end, q.test, q.attrs)
caps = [q for n in ('offset_fit', 'embedding') for q in by[n] if q.end == 'cap' and q.spent > 1000]
print('questions that reached their cap:')
for q in sorted(caps, key=lambda q: -q.ns)[:10]:
    print('  ', q.name, q.cap, q.spent, t(q.ns), q.scalar, q.test, q.attrs)
g = [q for q in by['volume.refine'] if q.spent > 0]
kids = defaultdict(float)
for q in by['volume.settle']:
    kids[(q.file, q.parent)] += q.ns
row('volume.refine less its settling (the interval reading again), a unit', g, spent, lambda q: q.ns - kids[(q.file, q.seq)])
print('  settling is', sum(kids[(q.file, q.seq)] for q in g) / sum(q.ns for q in g), 'of the refining that spent a unit')
a = by['part_distance.ask']
print('embedding: asks before the walk', sum(q.ns * q.w for q in a) / sum(q.ns for q in by['embedding']), 'of the time;',
      'under an inner counter in the walk', sum(q.counted for q in by['embedding.walk']) / sum(q.ns for q in by['embedding.walk']),
      ', in the asks', sum(q.counted * q.w for q in a) / sum(q.ns * q.w for q in a))
