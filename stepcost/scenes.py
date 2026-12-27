"""The tour by scene: what each took, and its dearest volumes and faces.

scenes.py <log dir>    a record belongs to the first scene whose mark comes after it
"""
import sys
from collections import defaultdict
from read import load, t
qs, _, _ = load(sys.argv[1])
marks = sorted((q.seq, q.name[6:]) for q in qs if q.name.startswith('scene:'))
import bisect
at = [m[0] for m in marks]
# Scenes are built before the tour runs their stops, so a mark ends its scene.
def scene(q):
    i = bisect.bisect_left(at, q.seq)
    return marks[i][1] if i < len(marks) else 'after the last'
tot = defaultdict(lambda: defaultdict(float))
for q in qs:
    if q.name.startswith('scene:'): continue
    if q.parent == 0 or q.depth == 0: tot[scene(q)]['framed'] += q.ns * q.w
    if q.name in ('volume.reading', 'volume.refine', 'volume.rederive'): tot[scene(q)][q.name[7:]] += q.ns * q.w
print('recorded, 0.1 ms or a sampled one: scene, framed, first reading, refining, rederive')
for s, d in sorted(tot.items(), key=lambda x: -x[1]['framed'])[:14]:
    print(f'  {s:24s}', *(f'{t(d[k]):>9s}' for k in ('framed', 'reading', 'refine', 'rederive')))
kids = defaultdict(list)
for q in qs:
    if q.name == 'face_flux': kids[(q.file, q.parent)].append(q)
for n in ('volume.reading', 'volume.refine'):
    print(n)
    for q in sorted((q for q in qs if q.name == n), key=lambda q: -q.ns)[:8]:
        print(f'  {t(q.ns):>8s} {q.spent:>12,} units {t(q.ns / max(q.spent, 1)):>8s} each, cap {q.cap:,}, {q.end or "-"} [{q.scalar}] {scene(q)}', q.attrs)
        for f in sorted(kids[(q.file, q.seq)], key=lambda f: -f.ns)[:3]:
            print(f'       face {t(f.ns)} {f.spent:,} units, inside other frames {t(f.child)}', f.attrs, {k: v for k, v in f.leaf.items() if v})
