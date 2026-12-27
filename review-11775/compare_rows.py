"""Rows, outcomes and bits of the PR against main, by seed, operation and
half-edge. Usage: compare_rows.py main.txt pr.txt [main pr ...]"""
import re, sys
from collections import Counter
for a, b in zip(sys.argv[1::2], sys.argv[2::2]):
    def read(f):
        rows, out = {}, {}
        for l in open(f):
            m = re.match(r'  ROW (\d+ \S+ HalfEdgeKey\(\S+\)) (.*)', l)
            if m: rows[m[1]] = m[2]; continue
            m = re.match(r'  (\d+) (U|I|A-B|B-A)(\d) (\d+)ms (.*)', l)
            if m: out[(m[1], m[2])] = (int(m[4]), m[5])
        return rows, out
    (ra, oa), (rb, ob) = read(a), read(b)
    both = set(oa) & set(ob); keys = {k for k in set(ra) | set(rb) if tuple([k.split()[0], k.split()[1][:-1]]) in both}
    print(a, b, 'operations', len(both), 'outcomes differ', sum(oa[k][1] != ob[k][1] for k in both), 'builds', sum(oa[k][1].startswith('V') for k in both))
    for k in both:
        if oa[k][1] != ob[k][1]: print('  OUTCOME', k, '| main', oa[k][1][:150], '| pr', ob[k][1][:150])
    c = Counter()
    for k in sorted(keys):
        x, y = ra.get(k), rb.get(k)
        if x == y: c['same ' + x.split()[0]] += 1
        else:
            c['DIFFER'] += 1
            if c['DIFFER'] <= 12: print('  ROW', k, '\n    main', x, '\n    pr  ', y)
    print('  rows', dict(c))
    fresh = lambda r: Counter((v.split()[0], 'refused' if 'REFUSED' in v else re.search(r'fresh (\w+)', v)[1]) for v in r.values())
    print('  against a fresh derivation: main', dict(fresh(ra)), '| pr', dict(fresh(rb)))
    t = [(ob[k][0], oa[k][0]) for k in both if oa[k][0] > 300 and oa[k][1].startswith('V')]
    if t: print('  time pr/main', round(sum(x for x, _ in t) / sum(y for _, y in t), 3))
