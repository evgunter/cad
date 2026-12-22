#!/usr/bin/env python3
"""Drive V-notch asks: notch.py BIN OUTDIR MODE JOBS ASK...
ASK is Tip:lo:hi. MODE `plain` (no probe: verdict, splits, time of record) or
`trace` (the probe's counts and split log). JOBS at once, each under an address cap (ASK_CAP_GB, default 7) and ASK_TIMEOUT (240 s). Appends one JSON line per ask to OUTDIR/MODE.jsonl."""
import json, os, re, resource, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
BIN, OUT, MODE, JOBS = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
EXTRA = dict(kv.split("=", 1) for kv in os.environ.get("ASK_ENV", "").split(",") if kv)
def one(ask):
    tip, lo, hi = ask.split(":")
    env = dict(os.environ, NOTCH_TIP=tip, NOTCH_LO=lo, NOTCH_HI=hi, RUST_MIN_STACK="8388608", **EXTRA)
    log = f"{OUT}/{MODE}-{tip}-{lo}-{hi}.log"
    if MODE != "plain":
        if os.path.exists(log): os.remove(log)
        env["CAD_DOCBOX_OUT"] = log
    cap = lambda: resource.setrlimit(resource.RLIMIT_AS, (int(float(os.environ.get("ASK_CAP_GB", "7")) * 1e9),) * 2)
    t0 = time.time()
    p = subprocess.Popen([BIN, "--exact", "review_notch_over_a_box::scratch_notch_family", "--nocapture", "--test-threads=1"],
                         env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, preexec_fn=cap)
    try: out, _ = p.communicate(timeout=float(os.environ.get("ASK_TIMEOUT", "240")))
    except subprocess.TimeoutExpired: p.kill(); out, _ = p.communicate(); out += "\nTIMEOUT"
    r = dict(tip=tip, lo=float(lo), hi=float(hi), rc=p.returncode, wall=round(time.time() - t0, 2))
    m = re.search(r"^.*NOTCH \w+ \[.*?\]: (.*) \(([\d.]+[mµn]?s)\)$", out, re.M)
    if m: r["verdict"], r["time"] = m.groups()
    else: r["verdict"] = "KILLED " + out[-300:]
    m = re.search(r"splits: (\d+)", out); r["splits"] = int(m.group(1)) if m else None
    m = re.search(r"^COUNTS (.*)$", out, re.M); r["counts"] = m.group(1) if m else ""
    m = re.search(r"^SPLITS (.*)$", out, re.M); r["split_kinds"] = m.group(1) if m else ""
    with open(f"{OUT}/{MODE}.jsonl", "a") as f: f.write(json.dumps(r) + "\n")
    k = re.search(r"stop: (\w+)", r["verdict"]); ab = re.search(r"a: FaceKey\((\w+)\), b: FaceKey\((\w+)\)", r["verdict"])
    short = (k.group(1) if k else r["verdict"][:60]) + (" " + "/".join(ab.groups()) if ab else "")
    print(f"{tip} [{lo}, {hi}] {short} splits={r['splits']} t={r.get('time')} rc={r['rc']}", flush=True)
with ThreadPoolExecutor(JOBS) as ex: list(ex.map(one, sys.argv[5:]))
