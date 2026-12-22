#!/usr/bin/env python3
"""members.py for the round hole: rh_members.py BIN CRATE FORCE OUT lo hi [N].
A member is the leaf [t, t + 1e-12] (the driver takes no empty leaf); only the
first Sym<Interval> ask of each log, the notched block's, is read. Writes the
logs members.py writes, so show.py reads them."""
import collections, os, subprocess, sys
BIN, CRATE, FORCE, OUT, lo, hi = sys.argv[1:7]; N = int(sys.argv[7]) if len(sys.argv) > 7 else 5
lo, hi = float(lo), float(hi); os.makedirs(OUT, exist_ok=True)
def run(a, b, name):
    raw, log = f"{OUT}/raw-{name}.log", f"{OUT}/{name}.log"
    if os.path.exists(raw): os.remove(raw)
    env = dict(os.environ, CAD_LEAVES=f"{a!r}:{b!r}", CAD_GATE_LOG="1", CAD_GATE_PAIRS="500", CAD_DOCBOX_OUT=raw, CAD_FORCE=FORCE, CAD_WIM_CAP="1", RUST_MIN_STACK="8388608", NEXTEST_TEST_NAME="rh")
    subprocess.run([BIN, "--exact", "witness_premises_rows::scratch_notch_leaves", "--include-ignored", "--nocapture"], env=env, cwd=CRATE, capture_output=True)
    on, res, cur = False, {}, None
    with open(log, "w") as out:
        for line in open(raw):
            f = line.rstrip("\n").split("\t")
            if f[1] == "ASKBOX":
                if on: break
                on = "Sym<" in f[2]
            if not on: continue
            out.write(line)
            if f[1] == "FORCED": cur = f[2] + " " + f[3]
            elif f[1] == "FORCED-SPLIT" and cur: res[cur] = " ".join(x for x in f[2:] if x)
            elif f[1] == "FORCED-OUT" and cur: res[cur] = (f[2].split()[0], res.get(cur, "")); cur = None
    os.remove(raw); return res
fam = run(lo, hi, "force-family"); mem = [run(t, t + 1e-12, f"force-m{k}") for k, t in enumerate(lo + (hi - lo) * i / (N - 1) for i in range(N))]
print("family", collections.Counter(v[0] for v in fam.values())); [print("member", k, collections.Counter(v[0] for v in m.values())) for k, m in enumerate(mem)]
t = collections.Counter()
for c, (o, w) in fam.items():
    if o != "split": continue
    r = [m[c][0] for m in mem]; near = sum(x != "not-near" for x in r); bad = sum(x not in ("certified", "not-near") for x in r)
    w = " + ".join(p for p in w.split(" + ") if not p.startswith(("sep ", "order0 Graph")))[:230]
    t[(w, f"near at {near} of {N}" if near in (0, N) else "near at some", f"splits at {bad}" if bad else "clears")] += 1
for k, n in t.most_common(14): print(n, *k, sep=" | ")
