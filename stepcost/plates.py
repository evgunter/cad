"""The drilled plates: plates.py <dir>  (each plate's mark holds its operations)"""
import sys, glob
from reading import rows
R = {}
for r in rows(sys.argv[1]):
    pass
T = {}
for f in glob.glob(sys.argv[1] + '/*.tsv'):
    ops = []
    for l in open(f):
        p = l.rstrip('\n').split('\t')
        if p[0] not in 'DO' or len(p) < 35: continue
        a = {k: int(v) for k, v in (x.split('=', 1) for x in p[34].split(';') if x)}
        if p[0] == 'O' and p[34].startswith('outer=1;') and p[4] in ('nary_boolean', 'subtract'):
            ops.append((int(p[1]), int(p[2]), int(p[26]), a))
        if p[4].startswith('plate:'):
            m = [o for o in ops if o[1] == int(p[1])]; k = p[4].split(':'); s = lambda n: sum(o[3].get(n, 0) for o in m)
            T[(k[1], k[2], int(k[3]))] = (len(m), sum(o[2] for o in m), s('reading'), s('again'), s('checks'), s('first'), s('search'), s('n'), max(o[3]['most_faces'] for o in m))
print('| holes | drilled | faces | operations | work, millions | reading: first volumes | faces again | checks | first hulls | under none, over reading | searched, over reading | outermost questions |\n' + '|---' * 12 + '|')
for (k, h, n), (c, w, a, b, d, e, s, q, fc) in sorted(T.items()):
    rd = a + b + d + e; print(f'| {n} {k} | {h} | {fc} | {c} | {w/1e6:.3g} | {a/1e6:.3g} | {b/1e6:.3g} | {d/1e6:.3g} | {e/1e6:.3g} | {(w-rd)/rd:.2f} | {max(s-b, 0)/rd:.2g} | {q:,} |')
