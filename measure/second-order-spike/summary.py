"""MEASUREMENT ONLY: contacts.csv grouped per test, kind and scalar, worst case."""
import csv, sys
from collections import defaultdict

def n(x):
    return None if x in ("None", "") else float(x)

groups = defaultdict(list)
for r in csv.DictReader(open(sys.argv[1])):
    kind = r["kind"]
    kind = ("E" if r["at"].startswith("E") else "V") + ("S" if kind == "S" else "C")
    groups[(r["test"].split("::")[-1], kind, r["scalar"])].append(r)

def worst(rows, col):
    vals = [n(r[col]) for r in rows]
    return "never" if any(v is None for v in vals) else int(max(vals))

def wd(rows, col):
    vals = [n(r[col]) for r in rows]
    return "-" if any(v is None for v in vals) else int(max(vals))

print("| test | kind | scalar | contacts | |κ_rel| at vertex | ball | walk to | run@40 | dec pc / mvf | pass t3: pc / mvf / vx | pass cell-run: pc / mvf / vx (last) |")
print("|---|---|---|---|---|---|---|---|---|---|---|")
for (test, kind, sc), rows in sorted(groups.items(), key=lambda kv: (kv[0][1], kv[0][0], kv[0][2])):
    kv = [min(abs(n(r["vxlo"])), abs(n(r["vxhi"]))) if n(r["vxlo"]) * n(r["vxhi"]) > 0 else 0 for r in rows]
    ball = max(n(r["ball"]) for r in rows)
    t3 = all(r["t3"] != "None" for r in rows)
    runl = min(n(r["run_last"]) for r in rows)
    walk = max(int(n(r["walkmax"])) if r["walkmax"] != "None" else -1 for r in rows)
    cell = lambda c, l: f"{worst(rows, c)}..{min((int(n(r[l])) if n(r[l]) is not None else -1) for r in rows)}"
    print(f"| {test[:60]} | {kind} | {sc} | {len(rows)} | {min(kv):.3g}–{max(kv):.3g} | {ball:.2e} | {walk} | {runl:.1e} | {worst(rows,'pc_dec')} / {worst(rows,'mvf_dec')} | "
          + (f"{worst(rows,'pc_t3')} / {worst(rows,'mvf_t3')} / {worst(rows,'vx_t3')}" if t3 else "no tier-3 run")
          + f" | {cell('pc_cell_first','pc_cell_last')} / {cell('mvf_cell_first','mvf_cell_last')} / {cell('vx_cell_first','vx_cell_last')} |")
