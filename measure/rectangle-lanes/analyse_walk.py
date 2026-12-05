#!/usr/bin/env python3
"""Arm A: cylinder and cone rectangles on the ruled walk (`Trim::Walked`)
where `trimmed::walkable` admits them, against the curved lane.

usage: analyse_walk.py <dir-of-jsonl>

Run D of the shadow run (`walk`, `walk_mesh`, `walk_refusal`,
`walk_decline`); A is the curved lane (`off`). A face is counted once per
(body digest, chart-lane outcome, face index, δ label).
"""
import json, sys, glob, statistics, collections

d = sys.argv[1]
rows = [json.loads(l) for p in sorted(glob.glob(f"{d}/*.jsonl")) for l in open(p) if l.strip()]
faces, seen = [], set()
for r in rows:
    if r.get("kind") != "face" or not r.get("rectangle") or r["surface"] not in ("Cylinder", "Cone"):
        continue
    key = (r["digest"] or f"{r['ctx']}#{r['call']}", r["face"], r["delta"])
    if key in seen:
        continue
    seen.add(key)
    faces.append(r)


def q(xs, p):
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(round(p * (len(xs) - 1))))] if xs else float("nan")


print(f"# source: {d}; ruled rectangle cells {len(faces)}")
print("| chart | δ | faces | walked | declined (cause: n) | walk refused (variant: n) | meshed both | equal to curved | ratio where not: median / max / min | total/total | dev/δ max curved→walk | >δ(1+1e-9) | time walk/curved median |")
print("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
for c in ("Cylinder", "Cone"):
    for lab in ("base", "coarse", "fine"):
        fs = [f for f in faces if f["surface"] == c and f["delta"] == lab]
        if not fs:
            continue
        walked = [f for f in fs if f.get("walk") and f["walk"]["lane"] == "walked"]
        decl = collections.Counter(f["walk_decline"] for f in fs if f.get("walk_decline"))
        refused = collections.Counter(f["walk_refusal"]["variant"] for f in fs if f.get("walk_refusal") and f["off"] and f["off"]["ok"])
        both = [f for f in walked if f["off_mesh"] and f["walk_mesh"] and not f.get("walk_refusal")]
        eq = [f for f in both if f["walk_mesh"]["tris"] == f["off_mesh"]["tris"]]
        ne = [f["walk_mesh"]["tris"] / f["off_mesh"]["tris"] for f in both if f["walk_mesh"]["tris"] != f["off_mesh"]["tris"]]
        tot = sum(f["walk_mesh"]["tris"] for f in both) / max(1, sum(f["off_mesh"]["tris"] for f in both))
        dv0 = max((f["off_mesh"]["dev"] / f["d"] for f in both if f["off_mesh"]["dev"] is not None), default=float("nan"))
        dv1 = [f["walk_mesh"]["dev"] / f["d"] for f in both if f["walk_mesh"]["dev"] is not None]
        tr = [f["walk"]["ns"] / f["off"]["ns"] for f in both if f["off"] and f["off"]["ns"]]
        nes = f"{q(ne,.5):.3f} / {max(ne):.3f} / {min(ne):.3f}" if ne else "—"
        print(f"| {c} | {lab} | {len(fs)} | {len(walked)} | {dict(decl) or 0} | {dict(refused) or 0} | {len(both)} | {len(eq)} | {nes} | {tot:.4f} | "
              f"{dv0:.4f}→{max(dv1, default=float('nan')):.4f} | {sum(1 for x in dv1 if x > 1 + 1e-9)} | {statistics.median(tr) if tr else float('nan'):.2f} |")

print("\n## faces where the walk's count differs from the curved lane's (base δ, up to 12)")
k = 0
for f in faces:
    if f["delta"] == "base" and f.get("walk_mesh") and f.get("off_mesh") and f["walk_mesh"]["tris"] != f["off_mesh"]["tris"] and k < 12:
        k += 1
        t = f["ctx"].split("--exact ")[1].split()[0] if "--exact " in f["ctx"] else f["ctx"][-60:]
        print(f"- {f['surface']} {t} face {f['face']}: curved {f['off_mesh']['tris']} ({(f['off'] or {}).get('notes')}), walk {f['walk_mesh']['tris']}, cone {f.get('cone')}")
print("\n## walk refusals and declines, payloads")
done = set()
for f in faces:
    for key in ("walk_refusal",):
        r = f.get(key)
        if r and r["variant"] not in done:
            done.add(r["variant"])
            t = f["ctx"].split("--exact ")[1].split()[0] if "--exact " in f["ctx"] else f["ctx"][-60:]
            print(f"- {r['variant']}: {t} face {f['face']} δ {f['d']:g} curved ok {(f['off'] or {}).get('ok')}: `{r['error'][:220]}` notes {r.get('notes')}")
