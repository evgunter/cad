#!/usr/bin/env python3
"""Per-decision tallies of the meter (meter.patch) on two trees.

Usage: meter_tally.py <dir> ; reads <dir>/{mb,mh}-<eps>-<crate>.tsv and
prints, per (eps, crate, row), the count of each sign (P, N, Z, I) on
base and head, rows whose counts differ first.
"""

import collections
import glob
import os
import re
import sys

# The meter's prefixes; a line two appends interleaved into names two.
PREFIXES = (
    "curve_face_pose_",
    "curve_pair_pose_",
    "line_quadric_",
    "bool_point_in_solid",
    "bool_ray_",
)
NAME = re.compile(r"^[a-z0-9_]+$")


def clean(name):
    return NAME.match(name) and sum(name.count(p) for p in PREFIXES) == 1


def counts(path):
    c = collections.Counter()
    if os.path.exists(path):
        with open(path) as f:
            for line in f:
                parts = line.rstrip("\n").split("\t")
                if (
                    len(parts) == 2
                    and parts[1] in ("P", "N", "Z", "I")
                    and clean(parts[0])
                ):
                    c[tuple(parts)] += 1
    return c


def main():
    d = sys.argv[1]
    runs = sorted(
        {os.path.basename(p)[3:-4] for p in glob.glob(os.path.join(d, "m[bh]-*.tsv"))}
    )
    for run in runs:
        base, head = counts(f"{d}/mb-{run}.tsv"), counts(f"{d}/mh-{run}.tsv")
        names = sorted({k[0] for k in base} | {k[0] for k in head})
        rows = []
        for n in names:
            b = [base[(n, s)] for s in "PNZI"]
            h = [head[(n, s)] for s in "PNZI"]
            rows.append((b != h, n, b, h))
        print(f"# {run}: row  base P/N/Z/I  ->  head P/N/Z/I")
        for moved, n, b, h in sorted(rows, key=lambda r: (not r[0], r[1])):
            mark = "MOVED" if moved else "same"
            print(
                f"{mark}\t{n}\t" + "/".join(map(str, b)) + "\t" + "/".join(map(str, h))
            )


if __name__ == "__main__":
    main()
