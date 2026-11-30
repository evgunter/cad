#!/usr/bin/env python3
"""Summarize the departure unit's measurement: base against head test
outcomes per eps, and the probe's per-decision log (old lever's sign
beside the new door's verdict) per lane, predicate and carrier kind.

usage: summarize.py LOGDIR
"""
import collections, re, sys

d = sys.argv[1]
KIND = {1: "line", 2: "circle", 4: "ellipse", 8: "spiric/spline"}

def kinds(bits):
    bits = int(bits)
    return "+".join(v for k, v in KIND.items() if bits & k) or "-"

def num(x):
    """A logged length: an f64, or an Interval's enclosure read at its middle."""
    m = re.search(r"lo: ([^,]+), hi: ([^,]+),", x)
    if m:
        return (float(m.group(1)) + float(m.group(2))) / 2
    return float(x)

def outcomes(path):
    out = {}
    for line in open(path, errors="replace"):
        m = re.match(r"\s+(PASS|FAIL|SIGSEGV|SIGABRT|TIMEOUT)\s+\[.*?\]\s+\(.*?\)\s+(\S+ \S+)", line)
        if m:
            out[m.group(2)] = m.group(1)
    return out

for eps in ["1e-9", "1e-12"]:
    try:
        base, head = outcomes(f"{d}/base-{eps}.log"), outcomes(f"{d}/head-{eps}.log")
    except FileNotFoundError:
        continue
    moved = sorted(t for t in set(base) | set(head) if base.get(t) != head.get(t))
    print(f"## eps {eps}: {len(base)} base, {len(head)} head, {len(moved)} differ")
    for t in moved:
        print(f"  {t}: {base.get(t, 'absent')} -> {head.get(t, 'absent')}")

for eps in ["1e-9", "1e-12"]:
    try:
        rows = [l.rstrip("\n").split("\t") for l in open(f"{d}/probe-{eps}.tsv", errors="replace")]
    except FileNotFoundError:
        continue
    print(f"\n## probe eps {eps}")
    dep = collections.defaultdict(list)
    dec = collections.Counter()
    tests = collections.defaultdict(set)
    for r in rows:
        if r[0] == "departure" and len(r) >= 7:
            site = r[2].split("crates/")[-1]
            try:
                dep[(r[1], site, KIND.get(int(r[3]), r[3]))].append((num(r[4]), num(r[5]), num(r[6])))
            except ValueError:
                dep[(r[1], site, KIND.get(int(r[3]), r[3]))].append(None)
        elif r[0] == "decide" and len(r) >= 9:
            lane, name, k, kind, old, below, above, got = r[1:9]
            dec[(lane, name, kinds(k), kind, old, below, above, got)] += 1
            if len(r) > 9:
                tests[(lane, name, kinds(k), kind, old, below, above, got)].add(r[9])
    print("### departures: lane, site, carrier, n, old/below (min..max), above/below (min..max)")
    for key in sorted(dep):
        vals = [v for v in dep[key] if v and v[1] > 0]
        if not vals:
            print(f"  {key}: {len(dep[key])} (unread)")
            continue
        r1 = [o / b for o, b, a in vals]
        r2 = [a / b for o, b, a in vals]
        print(f"  {key}: n={len(dep[key])} old/below {min(r1):.4g}..{max(r1):.4g} above/below {min(r2):.4g}..{max(r2):.4g}")
    print("### per predicate: lane, predicate -> decisions, carriers seen, Between share, old-lever sign moved, straddles")
    per = collections.defaultdict(lambda: [0, set(), 0, 0, 0])
    for (lane, name, k, kind, old, below, above, got), n in dec.items():
        row = per[(lane, name)]
        row[0] += n
        row[1].add(k)
        row[2] += n if kind == "Between" else 0
        row[3] += n if old not in ("-", got) else 0
        row[4] += n if got == "Straddle" else 0
    for key in sorted(per):
        n, ks, between, moved, straddles = per[key]
        print(f"  {key}: n={n} carriers={sorted(ks)} between={between} moved={moved} straddles={straddles}")
    print("### decisions: lane, predicate, carriers, arm, old-sign, below, above, verdict: count")
    for key, n in sorted(dec.items()):
        mark = ""
        lane, name, k, kind, old, below, above, got = key
        if old not in ("-", got):
            mark = "  <-- MOVED"
        if got == "Straddle":
            mark += "  <-- STRADDLE"
        print(f"  {key}: {n}{mark}")
        if mark:
            for t in sorted(tests[key])[:6]:
                print(f"      {t}")
