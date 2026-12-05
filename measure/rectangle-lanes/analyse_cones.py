#!/usr/bin/env python3
"""Cone faces with the chart lane's rows off, from the three-way shadow run.

usage: analyse_cones.py <dir-of-jsonl>

Runs: A = main's routing (the `off` record), B = rectangles on the chart
lane (`on`), C = B with the cone rows off (`rowless`). Population (a): cone
faces the chart lane takes on main (A's lane is `chart`): A against C.
Population (b): cone rectangles: A (curved) against B and C. A face is
counted once per (body digest, face index, δ label).
"""
import json, sys, glob, statistics, collections

d = sys.argv[1]
rows = [json.loads(l) for p in sorted(glob.glob(f"{d}/*.jsonl")) for l in open(p) if l.strip()]
faces, seen = [], set()
for r in rows:
    if r.get("kind") != "face" or r["surface"] != "Cone":
        continue
    key = (r["digest"] or f"{r['ctx']}#{r['call']}", r["face"], r["delta"])
    if key in seen:
        continue
    seen.add(key)
    faces.append(r)

NEAR_APEX = 0.1   # least/greatest distance from the apex below this, apex excluded
THIN = 0.0873     # half-angle below 5 degrees


def group(f):
    c = f.get("cone") or {}
    a, ratio = c.get("alpha"), c.get("apex_ratio")
    if a is not None and a < THIN:
        return "near-cylinder (α<5°)"
    if ratio is None:
        return "unread"
    if ratio == 0:
        return "through the apex"
    if ratio < NEAR_APEX:
        return f"near apex (0<ratio<{NEAR_APEX})"
    return "rest"


def q(xs, p):
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(round(p * (len(xs) - 1))))] if xs else float("nan")


def notes(rec):
    return (rec or {}).get("notes") or {}


def describe(pop, base_key, base_mesh, alt_key, alt_mesh, alt_refusal):
    print(f"| group | δ | faces | meshed both | ratio median | p90 | max | min | total/total | refused | corr faces / max rounds / pts | fold faces / pts | dev/δ max base→alt | >δ(1+1e-9) alt | time ratio median | faces with reach-graded rows |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for g in sorted({group(f) for f in pop}):
        for lab in ["base", "coarse", "fine"]:
            fs = [f for f in pop if group(f) == g and f["delta"] == lab]
            if not fs:
                continue
            # A face the alternative refuses is re-run on its rows; it is
            # counted as refused and kept out of the ratios.
            both = [f for f in fs if f[base_mesh] and f[alt_mesh] and not f.get(alt_refusal)]
            rs = [f[alt_mesh]["tris"] / f[base_mesh]["tris"] for f in both]
            tot = (sum(f[alt_mesh]["tris"] for f in both) / sum(f[base_mesh]["tris"] for f in both)) if both else float("nan")
            refused = collections.Counter(f[alt_refusal]["variant"] for f in fs if f.get(alt_refusal) and f[base_key] and f[base_key]["ok"])
            graded = sum(1 for f in both if notes(f[alt_key]).get("rows", 0) > notes(f[alt_key]).get("sizing_rows", 0))
            corr = [notes(f[alt_key]) for f in both if notes(f[alt_key]).get("corr_added", 0) > 0]
            fold = [notes(f[alt_key]) for f in both if notes(f[alt_key]).get("fold_added", 0) > 0]
            dev_b = [f[base_mesh]["dev"] / f["d"] for f in both if f[base_mesh]["dev"] is not None]
            dev_a = [f[alt_mesh]["dev"] / f["d"] for f in both if f[alt_mesh]["dev"] is not None]
            tr = [f[alt_key]["ns"] / f[base_key]["ns"] for f in both if f.get(alt_key) and f.get(base_key) and f[base_key]["ns"]]
            print(f"| {g} | {lab} | {len(fs)} | {len(both)} | {q(rs,.5):.3f} | {q(rs,.9):.3f} | {max(rs, default=float('nan')):.3f} | {min(rs, default=float('nan')):.3f} | {tot:.3f} | "
                  f"{dict(refused) or 0} | {len(corr)} / {max((c.get('corr_rounds', 0) for c in corr), default=0):.0f} / {sum(c.get('corr_added', 0) for c in corr):.0f} | "
                  f"{len(fold)} / {sum(c.get('fold_added', 0) for c in fold):.0f} | {max(dev_b, default=float('nan')):.4f}→{max(dev_a, default=float('nan')):.4f} | "
                  f"{sum(1 for x in dev_a if x > 1 + 1e-9)} | {statistics.median(tr) if tr else float('nan'):.2f} | {graded} |")


a_pop = [f for f in faces if not f["rectangle"] and f["off"] and f["off"]["lane"] == "chart"]
walked = [f for f in faces if not f["rectangle"] and f["off"] and f["off"]["lane"] == "walked"]
b_pop = [f for f in faces if f["rectangle"]]
print(f"# source: {d}; cone face cells {len(faces)} (a: {len(a_pop)}, walked: {len(walked)}, b: {len(b_pop)})")
print(f"groups: α<5° first; then apex ratio (least/greatest distance from the apex over the face's mesh points) 0 = through the apex, <{NEAR_APEX} = near apex")
print("\n## (a) cone faces the chart lane takes on main: rows on (main) → rows off")
describe(a_pop, "off", "off_mesh", "rowless", "rowless_mesh", "rowless_refusal")
print(f"\n(walked-lane cone faces, which lay no lattice: {len(walked)} cells; rows off moves none of them: "
      f"{sum(1 for f in walked if f['off_mesh'] and f['rowless_mesh'] and f['off_mesh']['tris'] != f['rowless_mesh']['tris'])} differ)")
print("\n## (b) cone rectangles: curved lane → chart lane, rows on")
describe(b_pop, "off", "off_mesh", "on", "on_mesh", "chart_refusal")
print("\n## (b) cone rectangles: curved lane → chart lane, rows off")
describe(b_pop, "off", "off_mesh", "rowless", "rowless_mesh", "rowless_refusal")

print("\n## refusals with rows off, payloads (first per variant and population)")
done = set()
for f in faces:
    r = f.get("rowless_refusal")
    if r:
        k = (f["rectangle"], r["variant"])
        if k not in done:
            done.add(k)
            t = f["ctx"].split("--exact ")[1].split()[0] if "--exact " in f["ctx"] else f["ctx"][:60]
            print(f"- {'(b)' if f['rectangle'] else '(a)'} {r['variant']}: {t} face {f['face']} δ {f['d']:g} {group(f)}: `{r['error'][:240]}`")

print("\n## CertificateExceeded with rows off (population a, base face meshed on main): bound/requested")
xs = []
import re
for f in a_pop:
    r = f.get("rowless_refusal")
    if r and r["variant"] == "CertificateExceeded" and f["off"]["ok"]:
        m = re.search(r"bound: ([-0-9.e]+), requested: ([-0-9.e]+)", r["error"])
        if m:
            xs.append((float(m.group(1)) / float(m.group(2)), group(f), f["delta"]))
for g in sorted({x[1] for x in xs}):
    v = sorted(x[0] for x in xs if x[1] == g)
    print(f"- {g}: {len(v)} cells, bound/δ median {q(v,.5):.3f}, max {max(v):.3f}, min {min(v):.3f}")
tests = collections.Counter(f["ctx"].split("--exact ")[1].split()[0].split("::")[0] for f in a_pop if f.get("rowless_refusal") and f["off"]["ok"])
print("- by test module:", dict(tests))
