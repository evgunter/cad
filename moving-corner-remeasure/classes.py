#!/usr/bin/env python3
"""One row per trace log: departure splits by what ended them. classes.py LOG...
depA: the tagged reading that returned, on either face. depB (both presented, no
separator signs): `sides` where the corner's two axes are both signed and to
different sides, `axis` where one axis is unsigned, `value` where a piece off the
shared cell has no signed value, else `other`."""
import collections, os, re, sys
def cls(f):
    kind, tx, ty, why = f[2:6]
    if kind == "depA":
        t = tx or ty if not (tx and ty) else (tx if ty.startswith(("fourplus", "three", "other")) else ty)
        return "A " + t
    if "s=true t=true" in why and "s=true t=false" not in why and "s=false t=true" not in why: return "B sides"
    if "corner-axes" in why: return "B sides, axis"
    if "value Anchored" in why: return "B value"
    return "B other"
for p in sys.argv[1:]:
    c = collections.Counter(); face = collections.Counter()
    for line in open(p):
        f = line.rstrip("\n").split("\t")
        if len(f) > 6 and f[1] == "SPLIT":
            k = cls(f); c[k] += 1
            g = re.match(r"FaceKey\((\w+)\)/FaceKey\((\w+)\)", f[6]).groups()
            if k.startswith("A"): face[(k, g[0] if f[3] else g[1])] += 1
            else: face[(k, "/".join(g))] += 1
    print(os.path.basename(p)[6:-4], sum(c.values()), "; ".join(f"{k} {n}" for k, n in c.most_common(6)), "| top", ", ".join(f"{k[0]}@{k[1]} {n}" for k, n in face.most_common(3)))
