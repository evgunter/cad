#!/usr/bin/env python3
"""Of `box` outputs that hold both readings: the head's answers that differ
from the base's, carry no `undecided`, leave a reading open, and that some
member answers otherwise. A reader that drops an answered meeting's record
(topo's `meet_unlogged`) takes such an answer as decided."""
import sys
from collections import Counter

c = Counter()
for path in sys.argv[1:]:
    for l in open(path):
        x = l.rstrip("\n").split("\t")
        case, swap, note, bshape, bopen, hshape, hopen = x[:7]
        if not hshape.startswith("met"):
            continue
        same = bshape == hshape
        flagged = "undecided" in hshape
        others = []
        for m in x[7:]:
            shape = m.split("x ", 1)[1].split(" @")[0]
            if shape == hshape or not shape.startswith("met"):
                continue
            if shape.startswith("met 1 run=true (On,On,Along)") and "run=true" in hshape:
                continue
            if shape.replace(" undecided", "") == hshape.replace(" undecided", ""):
                continue
            others.append(m)
        key = ("same as base" if same else ("new" if not bshape.startswith("met") else "moved")) + (", flagged undecided" if flagged else "") + (", open" if hopen else ", clean")
        c[key] += 1
        if others:
            c[key + ": A MEMBER ANSWERS OTHERWISE"] += 1
            if not same and not flagged and c[key + ": A MEMBER ANSWERS OTHERWISE"] <= 6:
                print(f"{path.split('/')[-1]} case {case} swap {swap} | {note}\n  base {bshape} [{bopen}]\n  head {hshape} [{hopen}]")
                for m in others:
                    print("     ", m[:230])
for k, v in sorted(c.items()):
    print(f"{v:8d}  {k}")
