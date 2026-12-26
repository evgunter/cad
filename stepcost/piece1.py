"""The first piece: the offset fit, the embedding walk, the volume's quadrature.

piece1.py <log dir>
"""
import re, sys
from collections import defaultdict
from read import load, t, wq

qs, sums, files = load(sys.argv[1])
by = defaultdict(list)
for q in qs:
    by[q.name].append(q)
kids = defaultdict(list)
for q in qs:
    kids[(q.file, q.parent)].append(q)


def line(what, g, steps=lambda q: q.spent, ns=lambda q: q.ns, cap=None, where=True):
    g = [q for q in g if steps(q) > 0]
    if not g:
        print(what, 'none'); return
    v = sorted(((ns(q) / steps(q)), q) if False else (ns(q) / steps(q), i, q) for i, q in enumerate(g))
    a, b, c = wq([x[0] for x in v], [x[2].w for x in v], (.1, .5, .9))
    print(f'{what}: n={len(g)} steps {min(map(steps, g))}..{max(map(steps, g))}  p10 {t(a)}  p50 {t(b)}  p90 {t(c)}  max {t(v[-1][0])}'
          f'  p90/p10 {c / a:.1f}  max/p10 {v[-1][0] / a:.0f}' + (f'  whole cap p50 {t(b * cap)} p90 {t(c * cap)} max {t(v[-1][0]*cap)}' if cap else ''))
    if where:
        for x, tag in ((v[0], 'least'), (v[-1], 'most ')):
            q = x[2]
            print(f'    {tag} {t(x[0])} [{q.scalar}] {steps(q)} steps, {t(q.ns)}, {q.end}, {q.test}, {q.attrs}')


def nested(q, into, skip=()):
    """The time of the outermost counted questions under `q`, by name."""
    for k in kids[(q.file, q.seq)]:
        if k.kind == 'Q' and k.name not in skip:
            into[k.name] += k.ns * k.w
        else:
            nested(k, into, skip)


print('== offset fit')
line('fit, a sample', by['offset_fit'], cap=16384)
line('  a round, a sample of its grid', by['offset_fit.round'], where=False)
line('  the interpolation, a sample', by['offset_fit.interpolate'], where=False)
line('  the certificate, a sample', by['offset_fit.measure'], where=False)
tot = sum(q.ns for q in by['offset_fit'])
print('  certificate share', sum(q.ns for q in by['offset_fit.measure']) / max(tot, 1),
      ' meters (before any sample)', t(sum(q.ns for q in by['offset_fit.meters'])), 'of', t(sum(q.ns for q in by['offset_fit.door'])),
      ' re-certified, no cap', t(sum(q.ns for q in by['certify_offset_at'])), len(by['certify_offset_at']))

print('== embedding')
e = by['embedding']
line('embedding question, a pair settled', e, cap=65536)
w = [q for q in by['embedding.walk']]
line('  its walk alone, a pair settled', w, cap=65536)
line('  its walk alone, a pair visited', w, steps=lambda q: q.attrs.get('visited', 0))
line('  its walk less its nested searches, a pair visited', w, steps=lambda q: q.attrs.get('visited', 0), ns=lambda q: q.ns - q.counted)
line('  one pair', [q for q in by['pair'] if q.scalar == 'embedding.walk'])
tot = sum(q.ns for q in e)
wt = sum(q.ns for q in w)
print('  total', t(tot), 'the walk', t(wt), 'nested in the walk', t(sum(q.counted for q in w)), 'asks', t(sum(q.ns * q.w for q in by['part_distance.ask'])))
into = defaultdict(float)
for q in e:
    nested(q, into, skip=('embedding.walk',))
for k, v in sorted(into.items(), key=lambda x: -x[1])[:14]:
    print(f'     {k}: {t(v)} = {v / max(tot,1):.1%}')
print('  pairs by the carriers of their faces')
g = defaultdict(list)
for q in by['pair']:
    if q.scalar == 'embedding.walk':
        g[tuple(sorted((q.attrs['ka'], q.attrs['kb'])))].append(q)
for k, v in sorted(g.items(), key=lambda x: -sum(q.ns * q.w for q in x[1]))[:12]:
    print('    ', k, end=' '); line('', v, where=False)

print('== volume')
r = by['volume.refine']
line('refining, a unit', r, cap=64_000_000)
line('the reading (round 0, not charged), a unit', by['volume.reading'], cap=64_000_000)
for n in sorted(by):
    if n.startswith('quad@'):
        line('  lane ' + n, by[n])
z = [q for q in by['volume.reading'] if q.spent == 0]
print('  readings with no unit at all:', len(z), 'in', t(sum(q.ns for q in z)), 'most', t(max((q.ns for q in z), default=0)))
for n in ('volume.reading', 'volume.refine', 'volume.settle', 'volume.references', 'volume.rederive'):
    print('  total', n, t(sum(q.ns * q.w for q in by[n])), len(by[n]))
f = [q for q in by['face_flux']]
line('  a face, a unit', f)
into = defaultdict(float)
for q in by['volume.reading'] + r + by['volume.rederive']:
    nested(q, into)
for k, v in sorted(into.items(), key=lambda x: -x[1])[:10]:
    print(f'     nested {k}: {t(v)}')
