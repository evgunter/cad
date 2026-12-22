#!/usr/bin/env python3
"""Who asks the embedding question over a moving two-line corner: callers.py LOG...
Reads the ASKBOX lines (scalar, caller, faces, faces with a moving corner, each
`face:n=corners,w=widest chart coordinate,l=shortest edge at one`), one per ask."""
import collections, re, sys
tot = collections.Counter(); mov = collections.defaultdict(list)
for p in sys.argv[1:]:
    for line in open(p, errors="replace"):
        f = line.rstrip("\n").split("\t")
        if len(f) < 6 or f[1] != "ASKBOX": continue
        T = re.sub(r"geom_core::(\w+::)*", "", f[2]); tot[(f[3], T)] += 1
        if int(f[5]) and len(f) > 6:
            ws = [(float(a), float(b)) for a, b in re.findall(r"w=([^,]+),l=(\S+)", f[6])]
            w, l = max(ws, key=lambda x: x[0] / x[1] if x[1] else 9e9); mov[(f[3], T)].append((w, l, f[0]))
print("asks by caller and scalar:"); [print(" ", n, *k) for k, n in tot.most_common()]
print("asks with a moving two-line corner (chart spread w over its shortest edge l):")
for k, v in mov.items():
    r = sorted(w / l for w, l, _ in v if l); q = lambda p: r[min(len(r) - 1, int(p * len(r)))]
    print(" ", len(v), *k, f"w/l: min {r[0]:.2g} median {q(.5):.2g} p90 {q(.9):.2g} max {r[-1]:.2g};", len({t for *_, t in v}), "tests")
    by = collections.defaultdict(list)
    for w, l, t in v: by[t].append((w, l))
    for t, x in sorted(by.items(), key=lambda kv: -max(a / b for a, b in kv[1] if b))[:12]:
        w, l = max(x, key=lambda z: z[0]); print("     ", t, f"{len(x)} asks, widest w={w:.3g} at l={l:.3g}")
