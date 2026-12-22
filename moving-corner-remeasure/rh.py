#!/usr/bin/env python3
"""Drive the round hole over explicit leaves: rh.py BIN CRATE_DIR OUTDIR JOBS LEAF...
LEAF is lo:hi, the notch vertex's height. Each leaf is one process of
`scratch_notch_leaves` (depth 0); the first Sym<Interval> gate ask, the notched
block's, is reported. ASK_ENV adds variables (CAD_SPLIT_LOG=1 for splits.py)."""
import os, re, resource, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
BIN, CRATE, OUT, JOBS = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
EXTRA = dict(kv.split("=", 1) for kv in os.environ.get("ASK_ENV", "").split(",") if kv)
cap = lambda: resource.setrlimit(resource.RLIMIT_AS, (int(float(os.environ.get("ASK_CAP_GB", "4")) * 1e9),) * 2)
os.makedirs(OUT, exist_ok=True)
def one(leaf):
    log = f"{OUT}/rh{leaf}.tsv"
    if os.path.exists(log): os.remove(log)
    env = dict(os.environ, CAD_LEAVES=leaf, CAD_GATE_LOG="1", CAD_DOCBOX_OUT=log, RUST_MIN_STACK="8388608", NEXTEST_TEST_NAME="rh", **EXTRA)
    try: subprocess.run([BIN, "--exact", "witness_premises_rows::scratch_notch_leaves", "--include-ignored", "--nocapture"], env=env, cwd=CRATE, preexec_fn=cap, timeout=float(os.environ.get("ASK_TIMEOUT", "100")), capture_output=True)
    except subprocess.TimeoutExpired: pass
    asks = [l for l in open(log) if "\tGATE\t" in l and "Sym<" in l] if os.path.exists(log) else []
    if not asks: print(leaf, "no ask answered", flush=True); return
    f = asks[0].split("\t"); ab = re.search(r"a: FaceKey\((\w+)\), b: FaceKey\((\w+)\)", f[4])
    print(leaf, re.sub(r"\W.*", "", f[4]), "/".join(ab.groups()) if ab else "", re.search(r"splits: \d+", f[5]).group(0), f[3], flush=True)
with ThreadPoolExecutor(JOBS) as ex: list(ex.map(one, sys.argv[5:]))
