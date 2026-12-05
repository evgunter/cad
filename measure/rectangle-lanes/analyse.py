#!/usr/bin/env python3
"""Tables for the rectangle-lane measurement, from the shadow run's JSONL.

usage: analyse.py <dir-of-jsonl> [<label>]

Each body is counted once: rows are deduplicated by the curved lane's
base-δ mesh digest (the same body meshed by several tests is one body).
"""
import json, sys, glob, statistics, collections

d = sys.argv[1]
rows = []
for p in sorted(glob.glob(f"{d}/*.jsonl")):
    for line in open(p):
        line = line.strip()
        if line:
            rows.append(json.loads(line))

# Deduplicate by digest: keep the first call seen per digest.
# A body is its curved-lane base mesh digest and its chart-lane outcome:
# two bodies whose curved meshes agree byte for byte (a re-charted copy)
# can still differ on the chart lane, which reads their stored rows.
chart_outcome = {}
for r in rows:
    if r.get("kind") == "body" and r["delta"] == "base":
        on = r.get("on") or {}
        chart_outcome[(r["ctx"], r["call"])] = ("ok" if on.get("ok") else on.get("error", "")[:120], r.get("kept"))
for r in rows:
    if r.get("kind") == "face" and r["delta"] == "base" and r.get("chart_refusal"):
        k = (r["ctx"], r["call"])
        chart_outcome[k] = chart_outcome.get(k, ()) + (r["chart_refusal"]["variant"],)
first_call = {}
for r in rows:
    if r.get("kind") in ("body", "face"):
        key = (r["digest"] or f"nodigest:{r['ctx']}:{r['call']}", chart_outcome.get((r["ctx"], r["call"])))
        first_call.setdefault(key, (r["ctx"], r["call"]))
keep = set(first_call.values())
rows = [r for r in rows if r.get("kind") == "skip" or (r["ctx"], r["call"]) in keep]
bodies = [r for r in rows if r["kind"] == "body"]
faces = [r for r in rows if r["kind"] == "face"]
skips = [r for r in rows if r["kind"] == "skip"]


def q(xs, f):
    xs = sorted(xs)
    if not xs:
        return float("nan")
    k = min(len(xs) - 1, int(round(f * (len(xs) - 1))))
    return xs[k]


def test_of(ctx):
    parts = ctx.split()
    for i, a in enumerate(parts):
        if a == "--exact" and i + 1 < len(parts):
            return parts[i + 1]
    return parts[0].split("/")[-1] if parts else ctx


print(f"# source: {d}; bodies (distinct by base digest and chart-lane outcome): {len(set(first_call))}; "
      f"body rows {len(bodies)}; face rows {len(faces)}; fine-δ skips {len(skips)}")

charts = sorted({f["surface"] for f in faces})
LABELS = ["base", "coarse", "fine"]

print("\n## 1. triangles, chart lane over curved lane, per face (both lanes meshed the face)")
print("| chart | δ | faces | median | p90 | max | min | total/total | =1 | >1 | <1 |")
print("|---|---|---|---|---|---|---|---|---|---|---|")
for c in charts:
    for lab in LABELS:
        fs = [f for f in faces if f["surface"] == c and f["delta"] == lab and f["off_mesh"] and f["on_mesh"]
              and f["on"] and f["on"]["lane"] == "chart"]
        if not fs:
            continue
        rs = [f["on_mesh"]["tris"] / f["off_mesh"]["tris"] for f in fs]
        tot = sum(f["on_mesh"]["tris"] for f in fs) / sum(f["off_mesh"]["tris"] for f in fs)
        print(f"| {c} | {lab} | {len(fs)} | {q(rs,.5):.3f} | {q(rs,.9):.3f} | {max(rs):.3f} | {min(rs):.3f} | {tot:.3f} | "
              f"{sum(1 for x in rs if x == 1)} | {sum(1 for x in rs if x > 1)} | {sum(1 for x in rs if x < 1)} |")

print("\n## 2. where the ratio is not 1 (base δ): what differs")
print("| chart | faces ≠1 | nu differs | rows≠nv-1 | chart corr added>0 | curved corr added>0 | off-lattice bdry pts>0 | laid<cand | bverts differ |")
print("|---|---|---|---|---|---|---|---|---|")
for c in charts:
    fs = [f for f in faces if f["surface"] == c and f["delta"] == "base" and f["off_mesh"] and f["on_mesh"]
          and f["on"] and f["on"]["lane"] == "chart" and f["on_mesh"]["tris"] != f["off_mesh"]["tris"]]
    if not fs:
        print(f"| {c} | 0 | | | | | | | |")
        continue
    on = lambda f, k: f["on"]["notes"].get(k, 0)
    off = lambda f, k: f["off"]["notes"].get(k, 0) if f["off"] else 0
    print(f"| {c} | {len(fs)} | {sum(1 for f in fs if on(f,'nu') != off(f,'nu'))} | "
          f"{sum(1 for f in fs if on(f,'rows') != max(off(f,'nv') - 1, 0))} | "
          f"{sum(1 for f in fs if on(f,'corr_added') > 0)} | {sum(1 for f in fs if off(f,'corr_added') > 0)} | "
          f"{sum(1 for f in fs if on(f,'off_rim') + on(f,'off_side') + on(f,'off_box') > 0)} | "
          f"{sum(1 for f in fs if on(f,'laid') < on(f,'cand'))} | "
          f"{sum(1 for f in fs if f['on_mesh']['bverts'] != f['off_mesh']['bverts'])} |")

print("\n### 2b. the base-δ faces with the largest |log ratio| (up to 12)")
import math
fs = [f for f in faces if f["delta"] == "base" and f["off_mesh"] and f["on_mesh"] and f["on"] and f["on"]["lane"] == "chart"]
fs.sort(key=lambda f: -abs(math.log(f["on_mesh"]["tris"] / f["off_mesh"]["tris"])))
for f in fs[:12]:
    print(f"- {f['surface']} {test_of(f['ctx'])} face {f['face']}: {f['off_mesh']['tris']} → {f['on_mesh']['tris']}; "
          f"curved {f['off']['notes'] if f['off'] else None}; chart {f['on']['notes']}; "
          f"bverts {f['off_mesh']['bverts']}/{f['on_mesh']['bverts']}")

print("\n## 3. refusals and folds")
print("### chart lane refuses or panics where the curved lane meshed (faces kept on the curved lane to measure the rest)")
grp = collections.defaultdict(list)
both_ref = collections.defaultdict(list)
body_of = {(b["ctx"], b["call"], b["delta"]): b for b in bodies}
for f in faces:
    if f["chart_refusal"]:
        if f["off"] and f["off"]["ok"]:
            grp[(f["delta"], f["surface"], f["chart_refusal"]["variant"])].append(f)
        else:
            curved = body_of.get((f["ctx"], f["call"], f["delta"]), {}).get("off", {}).get("variant", "?")
            both_ref[(f["delta"], f["surface"], curved, f["chart_refusal"]["variant"])].append(f)
print("| δ | chart | variant | faces | example test | payload (first 220 chars) |")
print("|---|---|---|---|---|---|")
for k, v in sorted(grp.items()):
    print(f"| {k[0]} | {k[1]} | {k[2]} | {len(v)} | {test_of(v[0]['ctx'])} | `{v[0]['chart_refusal']['error'][:220]}` |")
print("\n### the curved lane refuses the same face too (its body's refusal, then the chart lane's)")
print("| δ | chart | curved lane | chart lane | faces | example test |")
print("|---|---|---|---|---|---|")
for k, v in sorted(both_ref.items()):
    print(f"| {k[0]} | {k[1]} | {k[2]} | {k[3]} | {len(v)} | {test_of(v[0]['ctx'])} |")
print("\n### bodies whose chart-lane run still refused after keeping every named face")
for b in bodies:
    if b["off"]["ok"] and not b["on"]["ok"]:
        print(f"- {b['delta']} {test_of(b['ctx'])}: {b['on']['variant']} `{b['on']['error'][:200]}`")
print("\n### the other way: curved lane refuses, chart lane meshes")
for b in bodies:
    if not b["off"]["ok"] and b["on"]["ok"]:
        print(f"- {b['delta']} {test_of(b['ctx'])}: curved {b['off']['variant']} `{b['off']['error'][:200]}`")
print("\n### both refuse")
bc = collections.Counter((b["delta"], b["off"].get("variant"), b["on"].get("variant")) for b in bodies if not b["off"]["ok"] and not b["on"]["ok"])
for k, n in sorted(bc.items()):
    print(f"- {k}: {n}")

print("\n## 4. is each mesh right")
for lab in LABELS:
    bs = [b for b in bodies if b["delta"] == lab]
    both = [b for b in bs if b["off"]["ok"] and b["on"]["ok"]]
    print(f"- {lab}: bodies {len(bs)}, both meshed {len(both)}; "
          f"closed curved/chart {sum(b['off']['closed'] for b in both)}/{sum(b['on']['closed'] for b in both)}; "
          f"wound {sum(b['off']['wound'] for b in both)}/{sum(b['on']['wound'] for b in both)}; "
          f"|ΔV|/|V| max {max([abs(b['on']['volume']-b['off']['volume'])/max(abs(b['off']['volume']),1e-300) for b in both] or [0]):.3e}")
print("\n| chart | δ | faces | curved dev/δ max | chart dev/δ max | curved >δ | chart >δ | chart coarser & ≤δ |")
print("|---|---|---|---|---|---|---|---|")
for c in charts:
    for lab in LABELS:
        fs = [f for f in faces if f["surface"] == c and f["delta"] == lab and f["off_mesh"] and f["on_mesh"]
              and f["off_mesh"]["dev"] is not None and f["on"] and f["on"]["lane"] == "chart"]
        if not fs:
            continue
        ro = [f["off_mesh"]["dev"] / f["d"] for f in fs]
        rn = [f["on_mesh"]["dev"] / f["d"] for f in fs]
        print(f"| {c} | {lab} | {len(fs)} | {max(ro):.4f} | {max(rn):.4f} | {sum(1 for x in ro if x > 1 + 1e-9)} | {sum(1 for x in rn if x > 1 + 1e-9)} | "
              f"{sum(1 for f in fs if f['on_mesh']['tris'] < f['off_mesh']['tris'] and f['on_mesh']['dev'] <= f['d'])} |")
over = [f for f in faces if f["on_mesh"] and f["on_mesh"]["dev"] is not None and f["on_mesh"]["dev"] > f["d"] * (1 + 1e-9)]
for f in over[:10]:
    print(f"- chart lane over δ: {f['surface']} {f['delta']} {test_of(f['ctx'])} face {f['face']}: dev/δ {f['on_mesh']['dev']/f['d']:.4f}")
over = [f for f in faces if f["off_mesh"] and f["off_mesh"]["dev"] is not None and f["off_mesh"]["dev"] > f["d"] * (1 + 1e-9)]
for f in over[:10]:
    print(f"- curved lane over δ: {f['surface']} {f['delta']} {test_of(f['ctx'])} face {f['face']}: dev/δ {f['off_mesh']['dev']/f['d']:.4f}")

print("\n## 5. wall time per face (median of reps, µs)")
print("| chart | δ | faces | curved median | chart median | chart/curved median of ratios | p90 ratio | sum curved ms | sum chart ms |")
print("|---|---|---|---|---|---|---|---|---|")
for c in charts:
    for lab in LABELS:
        fs = [f for f in faces if f["surface"] == c and f["delta"] == lab and f["off"] and f["on"]
              and f["off"]["ok"] and f["on"]["ok"] and f["on"]["lane"] == "chart"]
        if not fs:
            continue
        a = [f["off"]["ns"] / 1e3 for f in fs]
        b = [f["on"]["ns"] / 1e3 for f in fs]
        rs = [y / x for x, y in zip(a, b)]
        print(f"| {c} | {lab} | {len(fs)} | {statistics.median(a):.0f} | {statistics.median(b):.0f} | {statistics.median(rs):.2f} | {q(rs,.9):.2f} | {sum(a)/1e3:.1f} | {sum(b)/1e3:.1f} |")

print("\n## pole cells: sphere faces with a boundary within 1e-2 rad (chart latitude) of a pole")
pc = collections.Counter()
for f in faces:
    g = [m["pole_gap"] for m in (f["off_mesh"], f["on_mesh"]) if m and m["pole_gap"] is not None]
    if g and min(g) < 1e-2:
        pc[(f["delta"], "at pole" if min(g) == 0 else "near pole")] += 1
for k, n in sorted(pc.items()):
    print(f"- {k}: {n}")
