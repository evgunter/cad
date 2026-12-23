#!/usr/bin/env python3
"""face_pair_door outcome counts (door_meter.py), base against head, per
(eps, crate) run; with --tests, every test whose door counts differ.
Usage: door_tally.py <tallies-dir> <run> [--tests]"""
import collections
import glob
import os
import sys

d, run = sys.argv[1], sys.argv[2]
def load(side):
    tot = collections.Counter()
    per = collections.defaultdict(collections.Counter)
    for f in glob.glob(os.path.join(d, side, run, '*.tsv')):
        lines = open(f).read().splitlines()
        test = lines[0].split('\t', 1)[1] if lines and lines[0].startswith('#') else '?'
        for line in lines:
            c = line.split('\t')
            if len(c) == 3 and c[0] == 'face_pair_door':
                tot[c[1]] += int(c[2])
                per[test][c[1]] += int(c[2])
    return tot, per
(bt, bp), (ht, hp) = load('base'), load('head')
keys = sorted(set(bt) | set(ht))
print(f"== {run}: " + ", ".join(f"{k} {bt.get(k,0)}->{ht.get(k,0)}" for k in keys))
if '--tests' in sys.argv:
    for t in sorted(set(bp) | set(hp)):
        if bp.get(t) != hp.get(t):
            b, h = bp.get(t, {}), hp.get(t, {})
            print(f"   {t}: base {dict(b)} head {dict(h)}")
