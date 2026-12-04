#!/usr/bin/env python3
"""Sums the meter's per-thread lines into one tally per (predicate,
scalar, outcome) for each (ε, crate), and compares two runs.
Usage: tally.py <base-dir> <head-dir>"""
import collections
import glob
import os
import sys


def tallies(d):
    out = {}
    for f in sorted(glob.glob(os.path.join(d, "*.tsv"))):
        t = collections.Counter()
        for line in open(f):
            c = line.rstrip("\n").split("\t")
            if len(c) == 4:
                t[(c[0], c[1], c[2])] += int(c[3])
        out[os.path.basename(f)] = t
    return out


base, head = tallies(sys.argv[1]), tallies(sys.argv[2])
moved = 0
for name in sorted(set(base) | set(head)):
    b, h = base.get(name, collections.Counter()), head.get(name, collections.Counter())
    diff = {k: (b[k], h[k]) for k in set(b) | set(h) if b[k] != h[k]}
    print(f"== {name}: {sum(b.values())} decisions at base, {sum(h.values())} at head, "
          f"{len(set(b) | set(h))} (predicate, scalar, outcome) cells, {len(diff)} differ")
    for k, (x, y) in sorted(diff.items()):
        print(f"   {k[0]:48} {k[1].split('::')[-1]:10} {k[2]:13} base {x:>10} head {y:>10}")
    moved += len(diff)
print(f"cells that differ: {moved}")
