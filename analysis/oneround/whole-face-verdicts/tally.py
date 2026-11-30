#!/usr/bin/env python3
"""Tallies the meter's TSVs: per (file, site, scalar), how many readings of
`split_sector_coplanar` kept their verdict and how many moved, by direction
(base verdict -> door verdict). Usage: tally.py <dir> [--moved]"""
import collections, glob, os, sys
d = sys.argv[1]
show = "--moved" in sys.argv
for f in sorted(glob.glob(os.path.join(d, "*.tsv"))):
    t = collections.Counter()
    moved = []
    for line in open(f):
        c = line.rstrip("\n").split("\t")
        if len(c) < 8:
            continue
        site, ty, band, old, new = c[0], c[1].split("::")[-1], c[2], c[3], c[4]
        t[(site, ty, old, new)] += 1
        if old != new:
            moved.append(line.rstrip("\n"))
    print(f"== {os.path.basename(f)}: {sum(t.values())} readings, {len(moved)} moved")
    for (site, ty, old, new), n in sorted(t.items()):
        mark = "" if old == new else "   <-- moved"
        print(f"  {site:13} {ty:9} {old:9} -> {new:9} {n:6}{mark}")
    if show:
        for m in sorted(set(moved)):
            print("   ", m)


def levers(d):
    """Per (site, scalar) over every TSV in `d`: how the door's levers stand
    against the base's (f64 readings only, whose levers print as numbers):
    the range of above/base and of below/base."""
    import re
    num = re.compile(r"[-+]?\d+\.?\d*(?:e[-+]?\d+)?")
    stat = {}
    for f in sorted(glob.glob(os.path.join(d, "*.tsv"))):
        for line in open(f):
            c = line.rstrip("\n").split("\t")
            if len(c) < 8 or not c[1].endswith("f64") or "<" in c[1]:
                continue
            base = float(c[6])
            m = re.search(r"below: Lever\(([^)]*)\), above: Lever\(([^)]*)\)", c[7])
            if not m or base == 0.0:
                continue
            below, above = float(m.group(1)), float(m.group(2))
            s = stat.setdefault(c[0], [1e300, 0.0, 1e300, 0.0, 0])
            s[0] = min(s[0], above / base); s[1] = max(s[1], above / base)
            s[2] = min(s[2], below / base); s[3] = max(s[3], below / base)
            s[4] += 1
    for site, s in sorted(stat.items()):
        print(f"{site:13} n={s[4]:6}  above/base in [{s[0]:.6g}, {s[1]:.6g}]  below/base in [{s[2]:.6g}, {s[3]:.6g}]")


if "--levers" in sys.argv:
    levers(d)
