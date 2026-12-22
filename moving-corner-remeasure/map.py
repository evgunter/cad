#!/usr/bin/env python3
"""Where a V-notch family embeds, by its middle and half-width: map.py BIN OUTDIR JOBS.
Asked at 8,192 pairs (30 s, 2 GB), then every ask that budget ended is asked again
at the gate's 65,536 (OUTDIR/full). `E` embedded, `.` the pair budget, `g` another refusal, `k` killed."""
import json, os, subprocess, sys
here = os.path.dirname(os.path.abspath(__file__)); BIN, OUT, JOBS = sys.argv[1:4]
mids = [0.41 + 0.01 * k for k in range(19)]; hs = [0.0025, 0.005, 0.0075, 0.01, 0.015, 0.02, 0.03]
asks = [f"{t}:{m-h:.6g}:{m+h:.6g}" for t in ("Down", "Corner", "Right") for m in mids for h in hs]
os.makedirs(OUT, exist_ok=True); done = set()
p = f"{OUT}/plain.jsonl"
key = lambda t, lo, hi: (t, round(lo, 6), round(hi, 6))
if os.path.exists(p): done = {key(r["tip"], r["lo"], r["hi"]) for r in map(json.loads, open(p))}
todo = [a for a in asks if key(a.split(":")[0], *map(float, a.split(":")[1:])) not in done]
if todo: subprocess.run([sys.executable, f"{here}/notch.py", BIN, OUT, "plain", JOBS, *todo], env=dict(os.environ, NOTCH_PAIRS="8192", ASK_TIMEOUT="30", ASK_CAP_GB="2"), stdout=subprocess.DEVNULL)
R = {key(r["tip"], r["lo"], r["hi"]): r for r in map(json.loads, open(p))}
full = f"{OUT}/full"; os.makedirs(full, exist_ok=True); q = f"{full}/plain.jsonl"
load = lambda p: {key(r["tip"], r["lo"], r["hi"]): r for r in map(json.loads, open(p))} if os.path.exists(p) else {}
again = [a for a in asks if "Pairs" in R[key(a.split(":")[0], *map(float, a.split(":")[1:]))]["verdict"] and key(a.split(":")[0], *map(float, a.split(":")[1:])) not in load(q)]
if again: subprocess.run([sys.executable, f"{here}/notch.py", BIN, full, "plain", JOBS, *again], env=dict(os.environ, ASK_TIMEOUT="60", ASK_CAP_GB="3"), stdout=subprocess.DEVNULL)
R.update(load(q))
def c(r):
    v = r["verdict"]
    return "E" if v == "EMBEDDED" else "." if "Pairs" in v else "k" if v.startswith("KILLED") else "g"
for t in ("Down", "Corner", "Right"):
    print(t + "  middle " + " ".join(f"{m:.2f}"[1:] for m in mids))
    for h in hs: print(f"  ±{h:<7}   " + "   ".join(c(R[key(t, float(f'{m-h:.6g}'), float(f'{m+h:.6g}'))]) for m in mids))
