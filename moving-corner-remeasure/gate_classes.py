#!/usr/bin/env python3
"""The refusing asks of a traced gate_asks.sh run (TRACE=1, the probe tree), by what
their departure splits ended on: gate_classes.py DIR [open|shut]. `both` counts the
splits where no face's own plane signed the other face and no plane through the
shared cell was signed either (the two failures together); classes.py names the kinds."""
import collections, glob, os, sys
sys.argv, args = [sys.argv[0]], sys.argv
import classes, gate_table as g
door = args[2] if len(args) > 2 else "open"
for p in sorted(glob.glob(args[1] + "/*.tsv")):
    t = os.path.basename(p)[:-4]
    for l in open(p):
        f = l.rstrip("\n").split("\t")
        if f[0] != "ASK" or f[2] != "ran" or f[7].startswith("Embedded") or g.lab(f[3])[1] != door: continue
        c = collections.Counter(); both = n = 0; walk = ""
        for m in open(f"{args[1]}/trace-{t}/{f[1]}.log", errors="replace"):
            x = m.rstrip("\n").split("\t")
            if len(x) > 6 and x[1] == "SPLIT":
                n += 1; c[classes.cls(x)] += 1; w = x[5]
                both += ("carrier-of-x" in w) and ("carrier-of-y" in w)
        print(f"{f[3]} faces {f[4]} {g.verdict(f)} | departure splits {n}, both failing {both} | " + "; ".join(f"{k} {v}" for k, v in c.most_common(4)))
