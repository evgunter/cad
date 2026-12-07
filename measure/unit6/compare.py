#!/usr/bin/env python3
"""Face census: a strict two-sided join of BASE and AFTER.

Usage: compare.py BASE AFTER (each a census directory or a .jsonl.gz) [--list N] [--scale S]

Key = (test, body digest, delta, scale, face). A key read more than once
on one side with different values is a COLLISION and is listed whole,
never folded into the table. A key on one side only is ONE-SIDED and is
listed by test. Every other key is compared: equal / fewer / greater /
refused now / meshes now / refusal changed / both refuse alike.
"""
import collections
import glob
import gzip
import json
import sys


def load(d):
    rows = collections.defaultdict(list)
    files = [d] if d.endswith(".gz") else sorted(glob.glob(d + "/*.jsonl"))
    for f in files:
        for line in gzip.open(f, "rt") if f.endswith(".gz") else open(f):
            line = line.strip()
            if not line.startswith("{"):
                continue
            r = json.loads(line)
            k = (r["who"].split("::", 1)[-1] if r["who"].startswith(("all::", "mesh::", "sweep::")) else r["who"],
                 r["body"], r["delta"], r["scale"], r["face"])
            v = (r["surface"], r["lane"], r["tris"], r["err"], r["at_rest"])
            if v not in rows[k]:
                rows[k].append(v)
    return rows


def arg(name, default):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else default


base = load(sys.argv[1])
after = load(sys.argv[2])
nlist = int(arg("--list", "0"))
scale = arg("--scale", None)

coll_b = {k: v for k, v in base.items() if len(v) > 1}
coll_a = {k: v for k, v in after.items() if len(v) > 1}
only_b = sorted(set(base) - set(after))
only_a = sorted(set(after) - set(base))
print(f"keys: base {len(base)}, after {len(after)}; collisions base {len(coll_b)}, "
      f"after {len(coll_a)}; one-sided base {len(only_b)}, after {len(only_a)}")

tab = collections.defaultdict(collections.Counter)
diffs = collections.defaultdict(list)
for k in sorted(set(base) & set(after)):
    if k in coll_b or k in coll_a:
        continue
    if scale is not None and str(k[3]) != scale:
        continue
    (surf, lane, tris, err, _), (surf2, lane2, tris2, err2, rest2) = base[k][0], after[k][0]
    if surf == "Plane":
        continue
    cls = "rectangle" if lane == "Curved" else "chart"
    key = (cls, surf)
    t = tab[key]
    t["faces"] += 1
    if tris is not None and tris2 is not None:
        c = "equal" if tris == tris2 else ("greater" if tris2 > tris else "fewer")
    elif tris is not None:
        c = "refused_now"
    elif tris2 is not None:
        c = "meshes_now"
    else:
        c = "both_refuse_alike" if err == err2 else "refusal_changed"
    t[c] += 1
    if c != "equal" and c != "both_refuse_alike":
        diffs[(key, c)].append((k, lane, lane2, tris if tris is not None else err,
                                tris2 if tris2 is not None else f"{err2} at_rest {rest2}"))

cols = ["faces", "equal", "fewer", "greater", "refused_now", "meshes_now",
        "refusal_changed", "both_refuse_alike"]
print("| class | chart | " + " | ".join(cols) + " |")
for key in sorted(tab):
    print(f"| {key[0]} | {key[1]} | " + " | ".join(str(tab[key][c]) for c in cols) + " |")

if nlist:
    for (key, c), ds in sorted(diffs.items()):
        print(f"\n## {key} {c}: {len(ds)}")
        for d in ds[:nlist]:
            print("  ", d)


def by_test(keys):
    return collections.Counter(k[0] for k in keys)


print("\n## collisions (key read twice with different values), every one")
for side, coll in (("base", coll_b), ("after", coll_a)):
    for k, vs in sorted(coll.items()):
        print(f"  {side} {k}: {vs}")
print("\n## one-sided, by test")
for side, keys in (("base only", only_b), ("after only", only_a)):
    for who, n in sorted(by_test(keys).items()):
        print(f"  {side}: {who} ({n} keys)")
