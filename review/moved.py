#!/usr/bin/env python3
"""Of one `box` output that holds both readings (base, head): the rows whose
answer the head changed, and how the members stand to the head's answer."""
import sys
from collections import Counter

c = Counter()
shown = Counter()
for l in open(sys.argv[1]):
    x = l.rstrip("\n").split("\t")
    case, swap, note, bshape, bopen, hshape, hopen = x[:7]
    members = x[7:]
    if not hshape.startswith("met") or bshape == hshape:
        continue
    kind = ("new" if not bshape.startswith("met") else "moved") + (" clean" if hopen == "" else " open")
    c[kind] += 1
    bad = []
    for m in members:
        n, rest = m.split("x ", 1)
        shape = rest.split(" @")[0]
        if shape == hshape:
            continue
        if shape.startswith("refused") or shape == "PANIC":
            how = "member refuses"
        elif "run=true" in shape and "run=true" in hshape and shape.startswith("met 1 run=true (On,On,Along)"):
            how = "member a run by its middle alone"
        elif shape.replace(" undecided", "") == hshape.replace(" undecided", ""):
            how = "differs by undecided alone"
        else:
            how = "MEMBER ANSWERS OTHERWISE"
        bad.append((how, m))
    for how in {h for h, _ in bad}:
        c[f"{kind}: {how}"] += 1
        shown[(kind, how)] += 1
        if shown[(kind, how)] <= int(sys.argv[2]) if len(sys.argv) > 2 else 3:
            print(f"[{kind}: {how}] case {case} swap {swap} | {note}\n   base: {bshape} [{bopen}]\n   head: {hshape} [{hopen}]")
            for h, m in bad:
                print("     ", m[:260])
for k, v in sorted(c.items()):
    print(f"{v:8d}  {k}")
