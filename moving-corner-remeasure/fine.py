#!/usr/bin/env python3
"""Narrow families along the whole tip path: fine.py BIN OUTDIR JOBS HALF. Tiles
t in [0.4, 0.6] with families 2*HALF wide; prints those that do not embed (at
8,192 pairs, 30 s, 2 GB). Two spare ends stay out."""
import json, os, subprocess, sys
BIN, OUT, JOBS, h = *sys.argv[1:4], float(sys.argv[4]); here = os.path.dirname(os.path.abspath(__file__)); d = f"{OUT}/{h}"; os.makedirs(d, exist_ok=True)
n = round(0.1 / h); asks = [f"{t}:{0.4+2*h*k:.8g}:{0.4+2*h*(k+1):.8g}" for t in ("Down", "Corner", "Right") for k in range(n)]
if os.path.exists(f"{d}/plain.jsonl"): os.remove(f"{d}/plain.jsonl")
subprocess.run([sys.executable, f"{here}/notch.py", BIN, d, "plain", JOBS, *asks], env=dict(os.environ, NOTCH_PAIRS="8192", ASK_TIMEOUT="30", ASK_CAP_GB="2"), stdout=subprocess.DEVNULL)
R = [json.loads(l) for l in open(f"{d}/plain.jsonl")]
for t in ("Down", "Corner", "Right"):
    bad = sorted((r["lo"], r["hi"]) for r in R if r["tip"] == t and r["verdict"] != "EMBEDDED")
    print(f"width {2*h:g} {t}: {len(bad)} of {n} do not embed", bad[:12])
