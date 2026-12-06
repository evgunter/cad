#!/usr/bin/env python3
"""Compares two runs of the meter (apply-meter.py) per (ε, crate): each
test's tally of (predicate, scalar, outcome) against the same test's on
the other side, so a difference in one test that another cancels is
seen. The threads one run names alone are listed, not compared.
Usage: tally.py <base-dir> <head-dir>"""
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


base_runs, head_runs = tallies(sys.argv[1]), tallies(sys.argv[2])
differing_tests = 0
for name in sorted(set(base_runs) | set(head_runs)):
    bt = base_runs.get(name, {})
    ht = head_runs.get(name, {})
    both = sorted(set(bt) & set(ht))
    for who in sorted(set(bt) ^ set(ht)):
        side = "base" if who in bt else "head"
        print(f"   {name}: {side} alone runs {who} ({sum((bt.get(who) or ht.get(who)).values())} decisions)")
    decisions = [sum(sum(t[w].values()) for w in both) for t in (bt, ht)]
    cells = set()
    differ = []
    for who in both:
        b, h = bt[who], ht[who]
        cells |= set(b) | set(h)
        d = {k: (b[k], h[k]) for k in set(b) | set(h) if b[k] != h[k]}
        if d:
            differ.append((who, d))
    print(f"== {name}: {len(both)} tests both sides run, {decisions[0]} decisions at base, "
          f"{decisions[1]} at head, {len(cells)} (predicate, scalar, outcome) cells, "
          f"{len(differ)} tests differ")
    for who, d in differ:
        print(f"   {who}: " + ", ".join(
            f"{k[0]} {k[1].split('::')[-1]} {k[2]} {x}->{y}" for k, (x, y) in sorted(d.items())))
    differing_tests += len(differ)
print(f"tests that differ: {differing_tests}")
