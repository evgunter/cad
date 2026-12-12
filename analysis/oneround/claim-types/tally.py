#!/usr/bin/env python3
"""Per (predicate, outcome) decision counts, merge base against head, per
(eps, crate) run. The head's own new rows (`claim_rows_*`) are listed
apart: they exist only on the head. Usage: tally.py <tallies-dir>"""
import collections
import glob
import os
import sys
d = sys.argv[1]
def load(path):
    t = collections.Counter()
    for f in glob.glob(os.path.join(path, '*.tsv')):
        for line in open(f):
            c = line.rstrip('\n').split('\t')
            if len(c) == 3:
                t[(c[0], c[1])] += int(c[2])
    return t
runs = sorted(os.path.basename(p) for p in glob.glob(os.path.join(d, 'base', '*')) if os.path.isdir(p))
ok = True
for r in runs:
    b, h = load(os.path.join(d, 'base', r)), load(os.path.join(d, 'head', r))
    new = {k: v for k, v in h.items() if k[0].startswith('claim_rows')}
    h = {k: v for k, v in h.items() if not k[0].startswith('claim_rows')}
    keys = set(b) | set(h)
    moved = sorted(k for k in keys if b.get(k, 0) != h.get(k, 0))
    sites = len({k[0] for k in keys})
    print(f"== {r}: {sum(b.values())} decisions at base, {sum(h.values())} at head, {sites} predicate sites, {len(moved)} (site, outcome) cells moved; head-only claim rows: {sum(new.values())}")
    for k in moved:
        ok = False
        print(f"   MOVED {k[0]} {k[1]}: {b.get(k, 0)} -> {h.get(k, 0)}")
print("IDENTICAL" if ok else "DIFFERS")
