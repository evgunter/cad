"""Tallies what Profile::validate says of my smooth-joint loops, before (mutant 20) and at
head, against my oracle's label. usage: loops_report.py <eps>..."""
import sys, json, collections
def load(path):
    out = {}
    for l in open(path):
        p = [x.strip() for x in l.rstrip('\n').split(' | ')]
        out[p[0]] = p[1:]
    return out
def k(a): return 'ok' if a == 'ok' else ':'.join(a.split(':')[:3])
for eps in sys.argv[1:]:
    meta = {json.loads(l)['id']: json.loads(l) for l in open(f'data/loops_{eps}.meta')}
    h, b = load(f'data/loops_{eps}.out.m0'), load(f'data/loops_{eps}.out.m20')
    print('== eps', eps, len(h), 'loops;', sum(1 for m in meta.values() if m['bad']), 'that my oracle faults')
    lanes = ['f64', 'Interval', 'Dual64', 'Sym<Interval>']
    for i, lane in enumerate(lanes):
        c = collections.Counter()
        for lid in h:
            if i >= len(h[lid]) or lid not in b or i >= len(b[lid]): continue
            m = meta[lid]
            way = 'same way' if m['way'] > 0 else 'folds back'
            c[(way, m['kind'], 'oracle faults' if m['bad'] else 'oracle clean', k(b[lid][i]), '->', k(h[lid][i]))] += 1
        print(' lane', lane)
        for key in sorted(c): print('   ', key, c[key])
    # lanes that disagree at head
    dis = [(lid, [k(x) for x in h[lid]]) for lid in h if len({('ok' if x == 'ok' else 'err') for x in h[lid]}) > 1]
    print(' lanes disagree on ok/err at head:', len(dis))
    for d in dis[:12]: print('   ', d, {x: meta[d[0]][x] for x in ('kind', 'share', 'way', 'q', 'endr', 'bad')})
    # valid at head though my oracle faults the loop
    for lid in h:
        if meta[lid]['bad'] and any(x == 'ok' for x in h[lid]):
            print('  OK THOUGH FAULTED', lid, [k(x) for x in h[lid]], {x: meta[lid][x] for x in ('kind', 'share', 'way', 'q', 'endr', 'bad')})
    # still refused with smooth: true: is the wording true?
    c = collections.Counter()
    for lid in h:
        if h[lid][0].startswith('err') and ':1:' in h[lid][0][:40]:
            m = meta[lid]
            c[('same way' if m['way'] > 0 else 'folds back', m['kind'], 'share-1 %.0e' % abs(m['share'] - 1) if m['share'] != 1 else 'share 1', 'endr/eps %.0e' % (m['endr'] / float(eps)))] += 1
    print(' f64 refusals with smooth: true:')
    for key in sorted(c): print('   ', key, c[key])
