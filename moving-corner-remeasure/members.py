#!/usr/bin/env python3
"""Replay a family's refused cells on point bodies: members.py BIN FORCE OUT Tip lo hi [N].
The same chart rectangles, the same face pairs, read by the kernel's own
`certify_pair_in` over the family and at N members (default 5: the ends, the
middle, the quarters). Tallies: over how many members each cell certifies."""
import collections, os, re, subprocess, sys
BIN, FORCE, OUT, tip, lo, hi = sys.argv[1:7]; lo, hi = float(lo), float(hi)
N = int(sys.argv[7]) if len(sys.argv) > 7 else 5
def run(a, b, name):
    log = f"{OUT}/{name}.log"
    if os.path.exists(log): os.remove(log)
    env = dict(os.environ, NOTCH_TIP=tip, NOTCH_LO=repr(a), NOTCH_HI=repr(b), CAD_DOCBOX_OUT=log, CAD_FORCE=FORCE, CAD_WIM_CAP="1", RUST_MIN_STACK="8388608", NOTCH_PAIRS="2000")
    out = subprocess.run([BIN, "--exact", "review_notch_over_a_box::scratch_notch_family", "--nocapture", "--test-threads=1"], env=env, capture_output=True, text=True).stdout
    res, cur = {}, None
    for line in open(log):
        f = line.rstrip("\n").split("\t")
        if f[1] == "FORCED": cur = f[2] + " " + f[3]; res[cur] = {"near": f[4], "rec": []}
        elif f[1] == "FORCED-OUT": res[cur]["out"] = f[2].split()[0]; res[cur]["sep"] = float(f[2].split("sep=")[1]) if "sep=" in f[2] else None; cur = None
        elif cur and f[1] == "FORCED-SPLIT": res[cur]["why"] = " ".join(x for x in f[2:] if x)
        elif cur and f[1] == "REC": res[cur]["rec"].append(f[2:])
    v = re.search(r"NOTCH .*?: (\S+)", out)
    return res, (v.group(1) if v else out[-200:])
def reason(w):
    parts = [x for x in w.split(" + ")]
    return " + ".join(p for p in parts if not p.startswith(("sep ", "order0 Graph")))[:230]
fam, v = run(lo, hi, "force-family"); print("family", v, collections.Counter(r["out"] for r in fam.values()))
ts = [lo + (hi - lo) * k / (N - 1) for k in range(N)]
mem = []
for k, t in enumerate(ts):
    m, v = run(t, t, f"force-m{k}"); mem.append(m)
    print(f"member t={t:.6g}: whole ask {v}; the cells:", dict(collections.Counter(r["out"] for r in m.values())))
t = collections.Counter(); seps = collections.defaultdict(list)
for c, r in fam.items():
    if r["out"] != "split": continue
    ms = [m[c] for m in mem]
    near = sum(m["out"] != "not-near" for m in ms); bad = sum(m["out"] not in ("certified", "not-near") for m in ms)
    key = (reason(r["why"]), f"near at {near} of {N} members" if near in (0, N) else "near at some members", "clears where near" if near and not bad else f"splits at {bad}" if bad else "")
    t[key] += 1; seps[key] += [m["sep"] for m in ms if m["sep"] is not None]
print("refused cells, by the family's refusal and the members' readings:")
for k, n in t.most_common():
    v = sorted(seps[k]); print(n, *k, f"separation where not near: min {v[0]:.2g} median {v[len(v)//2]:.2g}" if v else "", sep=" | ")
