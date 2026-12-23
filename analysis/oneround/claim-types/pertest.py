#!/usr/bin/env python3
"""Per-test (predicate, outcome) counts: base against a second base run
(the control) and base against head. Usage: pertest.py <dir> <run>"""
import collections
import glob
import os
import sys
d, run = sys.argv[1], sys.argv[2]
def load(side):
    out = collections.defaultdict(collections.Counter)
    for f in glob.glob(os.path.join(d, side, run, '*.tsv')):
        lines = open(f).read().splitlines()
        if not lines or not lines[0].startswith('#'):
            continue
        test = lines[0].split('\t', 1)[1]
        for line in lines[1:]:
            n, o, c = line.split('\t')
            if not n.startswith('claim_rows'):
                out[test][(n, o)] += int(c)
    return out
b, b2, h = load('base'), load('base2'), load('head')
def differ(x, y):
    return sorted(t for t in set(x) | set(y) if x.get(t, collections.Counter()) != y.get(t, collections.Counter()))
ctrl, moved = differ(b, b2), differ(b, h)
print(f"== {run}: {len(b)} tests metered; base vs base: {len(ctrl)} differ; base vs head: {len(moved)} differ; head-only differences (not in the control): {len(set(moved) - set(ctrl))}")
for t in sorted(set(moved) | set(ctrl)):
    tag = ('control ' if t in ctrl else '        ') + ('head' if t in moved else '    ')
    print(f"   {tag}  {t}")
