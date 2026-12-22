#!/usr/bin/env python3
"""At the members of a replay (members.py's force-m*.log): of the cells near the
shared cell and certified, how many end on one face's plane as the separator (the
last record is that plane's signed rate), and how many otherwise. member_arms.py DIR..."""
import collections, glob, sys
for d in sys.argv[1:]:
    c = collections.Counter(); rest = collections.Counter()
    for p in glob.glob(d + "/force-m*.log"):
        cur = None
        for line in open(p):
            f = line.rstrip("\n").split("\t")
            if f[1] == "FORCED": cur = []
            elif cur is None: continue
            elif f[1] == "REC": cur.append(f[2:])
            elif f[1] == "FORCED-OUT":
                if f[2] == "certified":
                    s = [x for x in cur if x[0] == "sep"]
                    k = "no separator asked (a face vacuous)" if not s else "one face's plane" if s[-1][1] == "rate" and "Carrier" in s[-1][2] or s[-1][1] == "side" and "Carrier" in s[-1][2] else "other"
                    c[k] += 1
                    if k == "other": rest[" ".join(s[-1])[:70]] += 1
                cur = None
    print(d.split("/")[-1], dict(c), rest.most_common(2))
