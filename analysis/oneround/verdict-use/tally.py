#!/usr/bin/env python3
"""Sums the meter's per-thread lines into one tally per (predicate,
scalar, outcome) for each (ε, crate), over the threads (tests) both runs
name, and compares the two runs; the threads one run names alone are
listed. Usage: tally.py <base-dir> <head-dir>"""
import collections
import glob
import os
import sys


def tallies(d):
    out = {}
    for f in sorted(glob.glob(os.path.join(d, "*.tsv"))):
        t = collections.defaultdict(collections.Counter)
        for line in open(f):
            c = line.rstrip("\n").split("\t")
            if len(c) == 5:
                t[c[0]][(c[1], c[2], c[3])] += int(c[4])
        out[os.path.basename(f)] = t
    return out


def summed(per_thread, threads):
    t = collections.Counter()
    for who in threads:
        t.update(per_thread[who])
    return t


base_runs, head_runs = tallies(sys.argv[1]), tallies(sys.argv[2])
moved = 0
for name in sorted(set(base_runs) | set(head_runs)):
    bt = base_runs.get(name, collections.defaultdict(collections.Counter))
    ht = head_runs.get(name, collections.defaultdict(collections.Counter))
    both = set(bt) & set(ht)
    for who in sorted(set(bt) ^ set(ht)):
        side = "base" if who in bt else "head"
        print(f"   {name}: {side} alone runs {who} ({sum(bt.get(who, ht.get(who)).values())} decisions)")
    b, h = summed(bt, both), summed(ht, both)
    diff = {k: (b[k], h[k]) for k in set(b) | set(h) if b[k] != h[k]}
    print(f"== {name}: {sum(b.values())} decisions at base, {sum(h.values())} at head, "
          f"{len(set(b) | set(h))} (predicate, scalar, outcome) cells, {len(diff)} differ")
    for k, (x, y) in sorted(diff.items()):
        print(f"   {k[0]:48} {k[1].split('::')[-1]:10} {k[2]:13} base {x:>10} head {y:>10}")
    moved += len(diff)
print(f"cells that differ: {moved}")
