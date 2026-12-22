#!/usr/bin/env python3
"""The half-width a family about a middle stops embedding at: turn.py BIN
OUTDIR JOBS STEPS Tip:mid:emb:ref... — `emb` a half-width that embeds (0 where
none is known), `ref` one that does not. Bisects geometrically; every ask lands
in OUTDIR/turn.jsonl through notch.py. A killed ask counts as not embedded."""
import json, math, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
BIN, OUT, JOBS, STEPS = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
here = os.path.dirname(os.path.abspath(__file__))
def ask(tip, mid, h):
    r = subprocess.run([sys.executable, f"{here}/notch.py", BIN, OUT, "plain", "1", f"{tip}:{mid-h:.10g}:{mid+h:.10g}"], capture_output=True, text=True).stdout
    return "EMBEDDED" in r, r.strip()
def one(s):
    tip, mid, e, r = s.split(":"); mid, e, r = float(mid), float(e), float(r)
    if e == 0:
        h = r
        while True:
            h /= 2; ok, line = ask(tip, mid, h)
            if ok: e = h; break
            r = h; last = line
            if h < 1e-4: break
    last = ""
    for _ in range(STEPS):
        if not e: break
        h = math.sqrt(e * r); ok, line = ask(tip, mid, h)
        if ok: e = h
        else: r, last = h, line
    print(f"TURN {tip} mid={mid} embeds ±{e:.5g} refuses ±{r:.5g} | {last}", flush=True)
with ThreadPoolExecutor(JOBS) as ex: list(ex.map(one, sys.argv[5:]))
