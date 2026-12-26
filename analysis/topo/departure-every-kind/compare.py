#!/usr/bin/env python3
"""compare.py BASE NEW: two runs of sweep.rs, line by line against the
volumes that the lines carry. Prints the counts, and each line that is wrong
or that changed what it ends as."""
import collections
import sys

NEAR = 2e-4  # the overlap's own quadrature


def read(path):
    out = {}
    for line in open(path):
        *tag, want, got = line.rstrip("\n").split("|")
        try:
            off = float(got) - float(want)
            end = "right" if abs(off) < NEAR else "WRONG"
        except ValueError:
            end = got
        out["|".join(tag)] = (end, want, got)
    return out


base, new = read(sys.argv[1]), read(sys.argv[2])
assert base.keys() == new.keys(), "the two runs hold the same operations"
print(len(base), "operations")
moves = collections.Counter((base[k][0], new[k][0]) for k in base)
for (a, b), n in sorted(moves.items(), key=lambda m: -m[1]):
    print(f"{n:7} {a:40} -> {b}")
for k in base:
    if base[k][0] != new[k][0] or "WRONG" in (base[k][0], new[k][0]):
        print(k, "|", *base[k], "=>", *new[k])
