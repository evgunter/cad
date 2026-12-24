#!/usr/bin/env python3
"""table.py <profile> <mode> <kind>: ms (or a span's ms with stage/span) by N,
with the growth exponent fitted by least squares over the last three sizes."""
import json, math, os, sys
from statistics import median
prof, mode, kind = sys.argv[1:4]
here = os.path.dirname(os.path.abspath(__file__))
ms, peak, held = {}, {}, {}
for l in open(f"{here}/results/{prof}.jsonl"):
    try: r = json.loads(l)
    except ValueError: continue
    if r.get("mode") != mode or r.get("kind") != kind or "ms" not in r: continue
    k, n = r["stage"], r["n"]
    ms.setdefault(k, {}).setdefault(n, []).append(r["ms"])
    peak.setdefault(k, {}).setdefault(n, []).append(r["peak_bytes"] / 2**20)
    held.setdefault(k, {}).setdefault(n, []).append(r["held_bytes"] / 2**20)
    for s, (t, _) in r["spans"].items():
        ms.setdefault(f"  {k} / {s}", {}).setdefault(n, []).append(t)
ns = sorted({n for v in ms.values() for n in v})
def fit(v):
    p = [(math.log(n), math.log(median(v[n]))) for n in sorted(v) if median(v[n]) > 0][-3:]
    if len(p) < 2: return "   -"
    mx, my = sum(x for x, _ in p) / len(p), sum(y for _, y in p) / len(p)
    d = sum((x - mx) ** 2 for x, _ in p)
    return f"{sum((x-mx)*(y-my) for x, y in p)/d:5.2f}" if d else "   -"
def show(title, t, small):
    print(f"## {title}\n{'':62}" + "".join(f"{n:>11}" for n in ns) + "  n^")
    for k, v in t.items():
        if max(median(x) for x in v.values()) < small: continue
        print(f"{k[:62]:62}" + "".join(f"{median(v[n]):11.1f}" if n in v else f"{'':>11}" for n in ns) + "  " + fit(v))
show("ms", ms, float(os.environ.get("MIN_MS", 5)))
show("peak MiB above the stage's start", peak, 1)
show("held MiB after the stage", held, 1)
