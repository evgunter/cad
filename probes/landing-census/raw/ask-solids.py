"""Ask main's own embedding question of every finished f64 solid of the tests
listed in solids-before-12036-against-main-5dbd3b19450.tsv, and compare.

  git apply probes/landing-census/raw/ask-every-finished-solid.patch   # in CHECKOUT
  cargo test -p mesh -p sweep --test all --no-run                      # two binaries
  python3 ask-solids.py CHECKOUT MESH_BINARY SWEEP_BINARY OUT.tsv

Four tests at a time, 700 s each; ε is CAD_TOLERANCE_EPS's or the default.
Prints each solid whose verdict is not the one of the list's `after` column.
"""

import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

checkout, mesh, sweep, out = sys.argv[1:]
binary = {"mesh": mesh, "sweep": sweep}
listed = Path(__file__).parent.parent / "solids-before-12036-against-main-5dbd3b19450.tsv"
rows = [line.split("\t") for line in listed.read_text().splitlines()[1:]]
then = {(r[0], int(r[1])): r[6] for r in rows}


def ask(test):
    crate, name = test.split("::", 1)
    here = f"{checkout}/crates/{crate}"
    env = dict(
        os.environ,
        CARGO_MANIFEST_DIR=here,
        CAD_ASK="1",
        RUST_MIN_STACK="8388608",
        CAD_FUZZ_SEED="0x2c1dca6e366f5ef6",
    )
    args = ["timeout", "700", binary[crate], "--exact", name]
    args += ["--nocapture", "--include-ignored", "--test-threads=1"]
    said = subprocess.run(args, cwd=here, env=env, capture_output=True, text=True, errors="replace")
    asks = [line.split("\t") for line in said.stdout.splitlines() if line.startswith("ASK\t")]
    return test, asks


tests = list(dict.fromkeys(r[0] for r in rows))
with ThreadPoolExecutor(4) as pool, open(out, "w") as f:
    for test, asks in pool.map(ask, tests):
        for k, (_, faces, verdict, splits, seconds) in enumerate(asks):
            f.write(f"{test}\t{k}\t{faces}\t{verdict}\t{splits}\t{seconds}\n")
            was = then.get((test, k), "-")
            if was not in ("-", verdict):
                print(f"{test} ask {k}: {was} -> {verdict}")
        if len(asks) < sum(t == test for t, _ in then):
            print(f"{test}: {len(asks)} asks, fewer than listed")
