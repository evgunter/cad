#!/usr/bin/env python3
"""Base against head, per (predicate, outcome) in aggregate and per test.
Usage: tally_cmp.py <tallies-dir>"""
import collections, glob, os, sys
d = sys.argv[1]
def load(path):
    per = collections.defaultdict(collections.Counter)
    for f in glob.glob(os.path.join(path, '*.tsv')):
        lines = open(f).read().splitlines()
        if not lines: continue
        test = lines[0].split('\t', 1)[1] if lines[0].startswith('#') else f
        for line in lines[1:]:
            c = line.split('\t')
            if len(c) == 3:
                per[test][(c[0], c[1])] += int(c[2])
    return per
for r in sorted(os.path.basename(p) for p in glob.glob(os.path.join(d, 'base', '*')) if os.path.isdir(p)):
    b, h = load(os.path.join(d, 'base', r)), load(os.path.join(d, 'head', r))
    if not h: print(f"== {r}: head not run"); continue
    tot = lambda x: sum(sum(c.values()) for c in x.values())
    agg = lambda x: sum((c for c in x.values()), collections.Counter())
    ab, ah = agg(b), agg(h)
    cells = sorted(k for k in set(ab) | set(ah) if ab.get(k, 0) != ah.get(k, 0))
    only_h = sorted(t for t in h if t not in b); only_b = sorted(t for t in b if t not in h)
    differ = sorted(t for t in set(b) & set(h) if b[t] != h[t])
    print(f"== {r}: base {tot(b)} decisions in {len(b)} tests over {len({k[0] for k in ab})} names; head {tot(h)} in {len(h)} tests; cells moved in aggregate {len(cells)}; tests only on head {len(only_h)}, only on base {len(only_b)}, in both and differing {len(differ)}")
    for t in only_h: print("   head only:", t, sum(h[t].values()))
    for t in only_b: print("   base only:", t)
    for t in differ:
        ks = sorted(k for k in set(b[t]) | set(h[t]) if b[t].get(k, 0) != h[t].get(k, 0))
        print("   DIFFERS:", t, [(k, b[t].get(k, 0), h[t].get(k, 0)) for k in ks[:4]], '...' if len(ks) > 4 else '')
    hcells = [k for k in cells if not any(k in h[t] for t in only_h)]
    print("   aggregate cells moved outside the head-only tests:", len(hcells), hcells[:6])
