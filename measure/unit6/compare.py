#!/usr/bin/env python3
"""Compare two face-census directories (base, after): per chart, per scale.

Usage: compare.py BASE AFTER (each a census directory or a .jsonl.gz) [--list N] [--scale 1]
"""
import collections
import glob
import gzip
import json
import sys

def load(d):
    rows = {}
    conflicts = 0
    files = [d] if d.endswith(".gz") else glob.glob(d + "/*.jsonl")
    for f in files:
        for line in gzip.open(f, "rt") if f.endswith(".gz") else open(f):
            line = line.strip()
            if not line.startswith("{"):
                continue
            r = json.loads(line)
            k = (r["who"], r["body"], r["delta"], r["scale"], r["face"])
            v = (r["surface"], r["lane"], r["tris"], r["err"], r["at_rest"])
            if k in rows and rows[k] != v:
                conflicts += 1
            rows.setdefault(k, v)
    return rows, conflicts

base, bc = load(sys.argv[1])
after, ac = load(sys.argv[2])
nlist = int(sys.argv[sys.argv.index("--list") + 1]) if "--list" in sys.argv else 0
print(f"rows: base {len(base)} (conflicts {bc}), after {len(after)} (conflicts {ac})")

# Joined by body: a (body, delta, scale, face) seen under several tests is
# one face, and a row that moved to another test still meets its base row.
def bodykey(k):
    return (k[1], k[2], k[3], k[4])


after_by_body = {}
for k, v in after.items():
    after_by_body.setdefault(bodykey(k), v)

tab = collections.defaultdict(lambda: collections.Counter())
diffs = collections.defaultdict(list)
seen = set()
unmatched = collections.Counter()
for k, (surf, lane, tris, err, _rest) in base.items():
    bk = bodykey(k)
    if bk in seen:
        continue
    seen.add(bk)
    if bk not in after_by_body:
        unmatched[(k[0], lane)] += 1
        continue
    s2, lane2, tris2, err2, rest2 = after_by_body[bk]
    if surf == "Plane":
        cls = "plane"
    elif lane == "Curved":
        cls = "rectangle"
    else:
        cls = "chart(" + lane + ")"
    key = (k[3], cls, surf)
    t = tab[key]
    t["faces"] += 1
    if tris is not None and tris2 is not None:
        if tris2 == tris:
            t["equal"] += 1
        elif tris2 > tris:
            t["greater"] += 1
            diffs[key].append((k, lane, lane2, tris, tris2))
        else:
            t["fewer"] += 1
            diffs[key].append((k, lane, lane2, tris, tris2))
    elif tris is not None and tris2 is None:
        t["refused_now"] += 1
        diffs[key].append((k, lane, lane2, tris, err2 + " at_rest " + str(rest2)))
    elif tris is None and tris2 is not None:
        t["meshes_now"] += 1
        diffs[key].append((k, lane, lane2, err, tris2))
    else:
        if err == err2:
            t["same_refusal"] += 1
        else:
            t["refusal_changed"] += 1
            diffs[key].append((k, lane, lane2, err, err2))

print(f"base faces with no after row: {sum(unmatched.values())}")
for (who, lane), n in unmatched.most_common(int(sys.argv[sys.argv.index("--unmatched") + 1]) if "--unmatched" in sys.argv else 0):
    print(f"  {n} {lane} {who}")
cols = ["faces", "equal", "fewer", "greater", "refused_now", "meshes_now", "same_refusal", "refusal_changed"]
print("| scale | class | surface | " + " | ".join(cols) + " |")
print("|---|---|---|" + "---|" * len(cols))
for key in sorted(tab, key=lambda x: (x[0] != 1, x)):
    t = tab[key]
    print(f"| {key[0]} | {key[1]} | {key[2]} | " + " | ".join(str(t[c]) for c in cols) + " |")
if nlist:
    for key in sorted(diffs, key=lambda x: (x[0] != 1, x)):
        print(f"\n### {key}")
        for d in diffs[key][:nlist]:
            print("  ", d)
