"""Each of my loops against the whole-span crossing check on every pair of its segments,
beside what Profile::validate says of it before (mutant 20) and at the head, at f64.
usage: loops_check.py <name>... (data/<name>.meta, .out.m0, .out.m20)"""
import sys, json, collections
from geo import Seg, crossings, judge

def truth(m, eps, n=3000):
    segs = [Seg(*s) for s in m['segs']]; k = len(segs); found = []; near = []
    for i in range(k):
        for j in range(i + 1, k):
            sh = []
            if j == i + 1: sh.append(('E', 'S'))
            if i == 0 and j == k - 1: sh.append(('S', 'E'))
            xs = [x for x in crossings(segs[i], segs[j], sh, eps, n) if x[1] > 1.0]
            if xs: found.append((i, j, round(min(x[0] for x in xs), 1)))
            w, info = judge(segs[i], segs[j], sh, eps, n=1500)
            if w: near.append((i, j, w[0][0], round(float(w[0][1]), 2)))
    return found, near

def load(path):
    out = {}
    for l in open(path):
        p = [x.strip() for x in l.rstrip('\n').split(' | ')]
        out[p[0]] = p[1]
    return out
def k(a): return 'ok' if a == 'ok' else ':'.join(a.split(':')[:3])

for name in sys.argv[1:]:
    eps = None
    metas = [json.loads(l) for l in open(f'data/{name}.meta')]
    eps = float(name.split('_')[-1])
    h, b = load(f'data/{name}.out.m0'), load(f'data/{name}.out.m20')
    c = collections.Counter(); notes = []
    for m in metas:
        lid = m['id']
        if lid not in h or lid not in b: continue
        found, near = truth(m, eps)
        label = 'crosses' if found else ('in band somewhere' if near else 'simple')
        way = 'same way' if m['way'] > 0 else 'folds back'
        c[(label, way, k(b[lid]), '->', k(h[lid]))] += 1
        if (found and h[lid] == 'ok') or (label == 'simple' and h[lid].startswith('err:NonSimple')) or (label == 'simple' and h[lid] != 'ok'):
            notes.append((lid, label, way, m['kind'], 'share %.12g q %.3g endr/eps %.3g' % (m['share'], m['q'], m['endr'] / eps), k(b[lid]), '->', h[lid][:150], found[:3]))
    print('==', name, len(metas), 'loops')
    for key in sorted(c): print('  ', key, c[key])
    for nt in notes: print('  !', nt)
