#!/usr/bin/env python3
"""Over a family's refused cells (members.py's force-family.log): what each arm
that parts the pair at a member does over the family. arms.py DIR..."""
import collections, re, sys
for d in sys.argv[1:]:
    cur, n, c, w = None, 0, collections.Counter(), []
    for line in open(d + "/force-family.log"):
        f = line.rstrip("\n").split("\t")
        if f[1] == "FORCED": cur = []; why = ""
        elif cur is None: continue
        elif f[1] == "REC": cur.append(f[2:])
        elif f[1] == "FORCED-SPLIT": why = " ".join(f[2:])
        elif f[1] == "FORCED-OUT":
            if f[2].startswith("split"):
                n += 1; val = [x for x in cur if x[0] == "sep" and x[1] in ("side", "order0") and "Carrier" in x[2]]
                k = ("cap unpresented" if "carrier-of-y: other unpresented" in why else "cap presented") + ", " + ("wall unpresented" if "carrier-of-x: other unpresented" in why else "wall presented, " + ("its side not zero on the cap's plane" if "side-not-zero Carrier" in why else "its corner or value unsigned on the cap's plane" if "carrier-of-x: a piece unsigned" in why else "other"))
                c[k] += 1
                for x in val:
                    a, b = map(float, re.search(r"\[([^,]+),([^\]]+)\]", x[2]).groups()); w.append(b - a)
            cur = None
    w.sort(); print(d.split("/")[-1], n, "cells:", "; ".join(f"{k} {v}" for k, v in c.most_common()), f"| wall side's value on the cap's plane, width median {w[len(w)//2]:.3g}, max {w[-1]:.3g}" if w else "")
