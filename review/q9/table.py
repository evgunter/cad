"""The body's two tables for reviewer q9's seed, judged by q9's oracle.
usage: table.py <dump-before> <dump-after>"""
import sys, struct, collections, json
import numpy as np
from geo import Seg, judge, shares, crossings

def unhx(w): return struct.unpack('>d', bytes.fromhex(w))[0]
def parse(line):
    head, seg, reader = [p.strip() for p in line.split('|')]
    w = head.split()
    cid, eps, shared = w[0], unhx(w[1]), w[2]
    segs = []; i = 3
    while i < len(w):
        n = 4 if w[i] == 'L' else 8
        segs.append(Seg(w[i], [unhx(x) for x in w[i + 1:i + 1 + n]])); i += 1 + n
    return cid, eps, shared, segs, seg.split()[1], reader.split()[1]

def klass(a, b, eps):
    """never / back / good for a corner whose first leg ends where the second starts."""
    E = 10 * eps; worst = 'good'; least = np.inf
    for one, other, end in [(a, b, 'E'), (b, a, 'S')]:
        s = shares(3000); P = one.pts(s); g = other.dist(P)
        if end == 'E': g = g[::-1]
        k = 0
        while k < len(g) and g[k] <= E: k += 1
        if k == len(g): return 'never', float(g.max() / eps)
        rest = g[k:]; least = min(least, float(rest.min() / eps))
        if rest.min() <= E: worst = 'back'
    return worst, least

before = {}
for line in open(sys.argv[1]):
    cid, eps, shared, segs, seg, reader = parse(line)
    before[cid] = reader
tab = collections.Counter(); moved = collections.Counter(); wrong = []; left = []
for line in open(sys.argv[2]):
    cid, eps, shared, segs, seg, reader = parse(line)
    was = before[cid].split(':')[0]; now = reader.split(':')[0]
    src = ''.join(c for c in cid if not c.isdigit())
    if was != now: moved[(src, was, now)] += 1
    if seg == 'clear': tab[(src, 'seg clear')] += 1
    newly = was != 'clear' and now == 'clear'
    if newly:
        sh = [('E', 'S')] if shared == 'ES' else []
        w, info = judge(segs[0], segs[1], sh, eps)
        tab[(src, 'newly clear', 'seg ' + seg)] += 1
        xs = [x for x in crossings(segs[0], segs[1], sh, eps) if x[1] > 1.0]
        if w or xs: wrong.append((cid, seg, w, xs[:3]))
    if seg == 'clear' and shared == 'ES':
        for when, r in (('before', was), ('after', now)):
            if r == 'refused':
                k, least = klass(segs[0], segs[1], eps)
                tab[(src, when, 'refused', k)] += 1
                if when == 'after' and k == 'good': left.append((cid, round(least, 4), reader[:60]))
    if seg == 'clear' and shared == '-':
        if was == 'refused' and now == 'clear': tab[(src, 'now answered')] += 1
        if now == 'refused':
            w, info = judge(segs[0], segs[1], [], eps, edge=0.0)
            tab[(src, 'still refused')] += 1
            left.append((cid, [round(x, 4) for x in info.get('least', [])], reader[:60]))
for k in sorted(tab, key=str): print(k, tab[k])
print('moved (source, before, after):', dict(moved))
print('newly clear and wrong by the oracle:', len(wrong)); [print(x) for x in wrong[:20]]
print('still refused, parting for good or apart:', len(left)); [print(x) for x in left[:60]]
