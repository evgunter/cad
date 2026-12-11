"""Base against head: battery lines joined by key, verdict moves tallied;
meter TSVs tallied per (site, verdict). Usage: compare.py <results dir>"""
import collections, sys, os
d = sys.argv[1]
def battery(side):
    m = {}
    for line in open(os.path.join(d, f"{side}-battery.tsv")):
        c = line.rstrip("\n").split("\t")
        m["\t".join(c[:-1])] = c[-1]
    return m
b, h = battery("base"), battery("head")
print(f"battery: base {len(b)} readings, head {len(h)}; keys only on one side: {len(set(b) ^ set(h))}")
fam = collections.Counter(); moves = collections.Counter(); examples = {}
for k in sorted(set(b) & set(h)):
    f = k.split("\t")[0] + " " + k.split("\t")[1]
    fam[f] += 1
    if b[k] != h[k]:
        moves[(f, b[k], h[k])] += 1
        examples.setdefault((f, b[k], h[k]), k)
for f, n in sorted(fam.items()):
    moved = sum(v for (ff, _, _), v in moves.items() if ff == f)
    print(f"  {f:22} {n:5} readings, {moved} moved")
for (f, o, n), v in sorted(moves.items()):
    print(f"    {f:22} {o:16} -> {n:16} {v:4}   e.g. {examples[(f, o, n)]}")
for eps in ["1e-9", "1e-12"]:
    t = {}
    for side in ["base", "head"]:
        p = os.path.join(d, f"{side}-meter-{eps}.tsv")
        t[side] = collections.Counter(l.rstrip("\n") for l in open(p)) if os.path.exists(p) else collections.Counter()
    print(f"meter eps {eps}: base {sum(t['base'].values())} decisions, head {sum(t['head'].values())}")
    for k in sorted(set(t["base"]) | set(t["head"])):
        print(f"  {k:40} base {t['base'][k]:8} head {t['head'][k]:8}  {t['head'][k] - t['base'][k]:+d}")
