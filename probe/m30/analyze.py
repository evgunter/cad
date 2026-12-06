#!/usr/bin/env python3
"""M30's analysis: the zero-width replay lines (`m30_probe.rs`) of one or
more runs, deduplicated by build key across processes.

usage: analyze.py <dir>... [--lane sym|iv] [--reps N]
"""
import collections
import glob
import json
import sys


def load(dirs):
    builds, driven = {}, set()
    for d in dirs:
        for f in sorted(glob.glob(f"{d}/*.jsonl")):
            test = None
            for raw in open(f):
                try:
                    line = json.loads(raw)
                except json.JSONDecodeError:
                    continue
                if line["k"] == "proc":
                    args = [a for a in line["args"][1:] if not a.startswith("-")]
                    test = args[0] if args else None
                elif line["k"] == "driven":
                    driven.add(line["pin"])
                elif line["k"] == "build":
                    line["test"] = line.get("thread") or test or "?"
                    if line["test"] in ("main", ""):
                        line["test"] = test or "?"
                    b = builds.setdefault(line["key"], line)
                    b.setdefault("tests", set()).add(line["test"])
    return builds, driven


def esc_nodes(lane):
    return [n for n in lane["nodes"] if n["esc"]]


def first_esc(lane):
    for n in lane["nodes"]:
        if n["esc"]:
            return n
    return None


def standing_diff(f64, lane):
    """The nodes whose standing differs, as (f64's, lane's, kind)."""
    out = []
    for a, b in zip(f64["nodes"], lane["nodes"]):
        if a["st"] != b["st"]:
            out.append((a["st"], b["st"], a["kind"]))
    return out


def headline(builds, lane):
    bs = [b for b in builds.values() if lane in b]
    esc = [b for b in bs if esc_nodes(b[lane])]
    diff = [b for b in bs if standing_diff(b["f64"], b[lane])]
    by_kind = collections.Counter()
    dirn = collections.Counter()
    for b in diff:
        d = standing_diff(b["f64"], b[lane])
        by_kind[d[0][2]] += 1
        dirn[(d[0][0], d[0][1])] += 1
    with_esc = sum(1 for b in diff if esc_nodes(b[lane]))
    decided_equal = sum(1 for b in bs if not esc_nodes(b[lane]) and not standing_diff(b["f64"], b[lane]))
    return {
        "builds": len(bs),
        "escalating": len(esc),
        "standing_differs": len(diff),
        "standing_differs_with_escalation": with_esc,
        "first_differing_node_kind": by_kind.most_common(),
        "direction": dirn.most_common(),
        "decided_and_equal": decided_equal,
        "stopped": sum(1 for b in bs if b[lane].get("stopped")),
        "with_axes": sum(1 for b in bs if b["axes"] > 0),
        "escalating_with_axes": sum(1 for b in esc if b["axes"] > 0),
        "f64_escalating": sum(1 for b in bs if esc_nodes(b["f64"])),
    }


def by_predicate(builds, lane, driven, reps):
    esc = [b for b in builds.values() if lane in b and esc_nodes(b[lane])]
    groups = collections.defaultdict(list)
    for b in esc:
        n = first_esc(b[lane])
        groups[n["esc"][0]].append(b)
    total = len(esc)
    acc = 0
    rows = []
    for pred, bs in sorted(groups.items(), key=lambda kv: -len(kv[1])):
        acc += len(bs)
        n0 = first_esc(bs[0][lane])
        kinds = collections.Counter(first_esc(b[lane])["kind"] for b in bs)
        fails = collections.Counter(
            (first_esc(b[lane])["st"], (first_esc(b[lane])["fail"] or "")[:80]) for b in bs
        )
        drv = sum(1 for b in bs if b["key"].split("|")[0] in driven)
        given = sum(1 for b in bs if b["given_box"])
        tests = collections.Counter(t for b in bs for t in b["tests"])
        rows.append({
            "pred": pred, "builds": len(bs), "cum": acc / total,
            "node_kinds": kinds.most_common(4),
            "standing": fails.most_common(3),
            "driven": drv, "witness_box": given,
            "axes>0": sum(1 for b in bs if b["axes"] > 0),
            "esc1": n0["esc1"], "sym": n0["sym"],
            "tests": [t for t, _ in tests.most_common(reps)],
            "n_tests": len(tests),
        })
    return total, rows


def main():
    args = sys.argv[1:]
    lane = "sym"
    reps = 5
    if "--lane" in args:
        i = args.index("--lane")
        lane = args[i + 1]
        del args[i:i + 2]
    if "--reps" in args:
        i = args.index("--reps")
        reps = int(args[i + 1])
        del args[i:i + 2]
    builds, driven = load(args)
    print(f"# lane {lane}; {len(builds)} distinct builds; {len(driven)} driven documents")
    print(json.dumps(headline(builds, lane), indent=1))
    total, rows = by_predicate(builds, lane, driven, reps)
    print(f"# escalating builds by first escalated predicate ({total})")
    for r in rows:
        print(json.dumps(r))


if __name__ == "__main__":
    main()
