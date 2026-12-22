#!/usr/bin/env python3
"""Tally a trace log's departure splits: splits.py LOG [FORCE_OUT N].
Per split line: kind (depA a face not presented, depB both presented and no
separator signs), the tagged reading that returned for x and for y, or the
readings that failed under the separators. With FORCE_OUT, N of the splits'
cell pairs (evenly through the walk) are written for CAD_FORCE."""
import collections, re, sys
rows = []
for line in open(sys.argv[1]):
    f = line.rstrip("\n").split("\t")
    if len(f) < 7 or f[1] != "SPLIT": continue
    rows.append(f[2:7])
tot = collections.Counter(); pairs = collections.Counter(); sizes = collections.defaultdict(list)
cell = re.compile(r"FaceKey\((\w+)\)/FaceKey\((\w+)\) x u\((.*?), (.*?)\) v\((.*?), (.*?)\) y u\((.*?), (.*?)\) v\((.*?), (.*?)\)")
for kind, tx, ty, why, cur in rows:
    key = (kind, f"x:{tx}" if tx else "", f"y:{ty}" if ty else "", why)
    m = cell.search(cur); g = m.groups(); c = [float(v) for v in g[2:]]
    tot[key] += 1; pairs[(g[0] + "/" + g[1], key)] += 1
    sizes[key].append((c[1] - c[0], c[3] - c[2], c[5] - c[4], c[7] - c[6]))
print("departure splits", len(rows))
for k, n in tot.most_common(12):
    s = sizes[k][len(sizes[k]) * 9 // 10:]
    med = [sorted(v)[len(v) // 2] for v in zip(*s)]
    print(n, " ".join(x for x in k if x), "| late cells x %.2gx%.2g y %.2gx%.2g" % tuple(med))
print("by pair:")
for (p, k), n in pairs.most_common(14): print(" ", n, p, " ".join(x for x in k if x)[:150])
if len(sys.argv) > 3:
    n = int(sys.argv[3]); step = max(1, len(rows) // n); seen = set()
    with open(sys.argv[2], "w") as out:
        for r in rows[::step]:
            g = cell.search(r[4]).groups()
            line = f"FaceKey({g[0]})/FaceKey({g[1]}) " + " ".join(g[2:])
            if line not in seen: seen.add(line); out.write(line + "\n")
