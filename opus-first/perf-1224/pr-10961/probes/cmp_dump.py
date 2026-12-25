#!/usr/bin/env python3
"""Compare two corpus name dumps (base, head): after taking off, in the
base's names, the wrapper that a cut (for its `from`), a fillet, a chamfer
and a shell wrote, and in the head's the copy's mark, each name should
stand on the same entity."""
import json, sys, collections

def load(path):
    out = {}
    for line in open(path):
        r = json.loads(line)
        out[(r["doc"], json.dumps(r["node"]))] = r
    return out

base, head = load(sys.argv[1]), load(sys.argv[2])
# continued nodes per doc: node json -> from read json (None: any read)
cont = collections.defaultdict(dict)
inst = collections.defaultdict(set)
for (doc, node), r in base.items():
    if r["kind"] in ("Subtract", "Fillet", "Chamfer", "Shell"):
        cont[doc][node] = json.dumps(r["from"]) if r["kind"] == "Subtract" else None
    if r["kind"] == "Instance":
        inst[doc].add(node)

def is_name(v):
    return isinstance(v, dict) and set(v.keys()) >= {"kind", "node", "path"}

def norm(v, doc, strip_from, strip_copy):
    if is_name(v):
        path = [norm(s, doc, strip_from, strip_copy) for s in v["path"]]
        node = json.dumps(v["node"])
        if path and isinstance(path[0], dict):
            head_seg = path[0]
            if strip_from and "From" in head_seg and node in cont[doc]:
                want = cont[doc][node]
                f = head_seg["From"]
                if want is None or json.dumps(f["read"]) == want:
                    inner = f["of"]
                    return canon({"kind": v["kind"], "node": inner["node"], "path": inner["path"] + path[1:]})
            if strip_copy and "Copy" in head_seg:
                inner = head_seg["Copy"]
                return canon({"kind": v["kind"], "node": inner["node"], "path": inner["path"] + path[1:]})
        return canon({"kind": v["kind"], "node": v["node"], "path": path})
    if isinstance(v, dict):
        d = {k: norm(x, doc, strip_from, strip_copy) for k, x in v.items()}
        if set(d.keys()) == {"a", "b"}:
            a, b = sorted([d["a"], d["b"]], key=lambda x: json.dumps(x, sort_keys=True))
            d = {"a": a, "b": b}
        return d
    if isinstance(v, list):
        xs = [norm(x, doc, strip_from, strip_copy) for x in v]
        if xs and all(isinstance(x, dict) for x in xs):
            xs = sorted(xs, key=lambda x: json.dumps(x, sort_keys=True))
        return xs
    return v

def canon(n):
    return n

tot = collections.Counter()
examples = collections.defaultdict(list)
for key in sorted(set(base) | set(head)):
    doc, node = key
    if key not in base or key not in head:
        tot["node only in " + ("base" if key in base else "head")] += 1
        continue
    b = collections.defaultdict(list)
    h = collections.defaultdict(list)
    for r in base[key]["rows"]:
        b[json.dumps(norm(r["name"], doc, True, False), sort_keys=True)].append(tuple(r["at"]))
    for r in head[key]["rows"]:
        h[json.dumps(norm(r["name"], doc, False, True), sort_keys=True)].append(tuple(r["at"]))
    raw_same = {json.dumps(r["name"], sort_keys=True) for r in base[key]["rows"]} == {json.dumps(r["name"], sort_keys=True) for r in head[key]["rows"]}
    tot["tables"] += 1
    tot["tables with the same raw names"] += raw_same
    bodies_b = sorted(a for r in base[key]["rows"] for a in r["at"])
    bodies_h = sorted(a for r in head[key]["rows"] for a in r["at"])
    if bodies_b != bodies_h:
        tot["tables whose entities moved"] += 1
        examples["moved"].append(key)
    for n in set(b) | set(h):
        if n in b and n in h:
            if sorted(b[n]) == sorted(h[n]):
                tot["names on the same entity"] += 1
            else:
                tot["NAMES ON ANOTHER ENTITY"] += 1
                examples["other"].append((key, n[:400], b[n], h[n]))
        elif n in b:
            tot["only in base (normalized)"] += 1
            examples["base"].append((key, base[key]["kind"], n[:600], b[n]))
        else:
            tot["only in head (normalized)"] += 1
            examples["head"].append((key, head[key]["kind"], n[:600], h[n]))
    # two normalized names collapsing to one row in either
    for side, m in (("base", b), ("head", h)):
        for n, ats in m.items():
            if len(ats) > 1:
                tot[f"normalized names that collide in {side}"] += 1
                examples["collide " + side].append((key, n[:300], ats))
for k, v in sorted(tot.items()):
    print(f"{v:8d}  {k}")
for k, xs in examples.items():
    print(f"--- {k}: {len(xs)}")
    for x in xs[:int(sys.argv[3]) if len(sys.argv) > 3 else 4]:
        print("   ", x)
