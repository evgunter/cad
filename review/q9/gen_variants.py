"""The same pairs turned, moved, mirrored and run backwards.
usage: gen_variants.py <prefix-in> <prefix-out> <how many base cases>"""
import sys, json, math, random
from geo import Seg, hx
rng = random.Random(77)
src, dst, n = sys.argv[1], sys.argv[2], int(sys.argv[3])
cases, meta = [], []
for i, line in enumerate(open(src + '.meta')):
    if i >= n: break
    m = json.loads(line)
    a, b = Seg(*m['a']), Seg(*m['b'])
    ang = rng.uniform(0, 2 * math.pi)
    var = {
        'base': (a, b),
        'rot': (a.moved(rot=ang), b.moved(rot=ang)),
        'quarter': (a.moved(rot=math.pi / 2), b.moved(rot=math.pi / 2)),
        'shift': (a.moved(shift=(0.37, -0.21)), b.moved(shift=(0.37, -0.21))),
        'mirror': (a.moved(mirror=True), b.moved(mirror=True)),
        'back': (b.reversed(), a.reversed()),
    }
    for name, (x, y) in var.items():
        cid = f"{m['id']}:{name}"
        cases.append(f"{cid} {hx(m['eps'])} {m['shared']} {x.words()} {y.words()}")
        meta.append(json.dumps({'id': cid, 'eps': m['eps'], 'tag': m['tag'], 'shared': m['shared'], 'a': [x.kind, x.v], 'b': [y.kind, y.v]}))
open(dst + '.cases', 'w').write('\n'.join(cases) + '\n')
open(dst + '.meta', 'w').write('\n'.join(meta) + '\n')
