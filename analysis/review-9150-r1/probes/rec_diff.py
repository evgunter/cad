#!/usr/bin/env python3
"""Review 9150 r1: the door-record verdict diff (recorder_patch.py), head vs base. Usage: rec_diff.py HEAD.tsv BASE.tsv"""
import sys, re, collections
def cls(door, out):
    if door == "pose":
        names = re.findall(r"\b[A-Z][A-Za-z]+\b", out)
        row = re.search(r'row: "([a-z_0-9]+)"', out); rung = re.search(r"rung: (\w+)", out)
        keep = [n for n in names if n not in ("Some", "None", "Point", "Vec", "Rounded", "Ok", "Err", "ConicPoly", "Interval", "DInterval", "Com", "NaN")][:4]
        return out.split()[0] + " " + ">".join(keep) + (" row=" + row.group(1) if row and out.startswith("Err") else "") + (" rung=" + rung.group(1) if rung else "")
    m = re.match(r"Ok roots=(\d+) .*windows=(\d+) \[(.*)\]", out)
    if not m: return out[:60]
    faults = sorted(set(re.sub(r"\{.*?\}|\(.*?\)", "", f)[:40] + (re.search(r'row: "([a-z_0-9]+)"', f).group(1) if re.search(r'row: "', f) else "") for f in m.group(3).split(";") if f))
    return "roots=%s windows=%s %s" % (m.group(1), m.group(2), ",".join(faults))
def load(p):
    d = collections.defaultdict(list)
    for l in open(p):
        t = l.rstrip("\n").split("\t")
        if len(t) != 4 or "review_" in t[0]: continue
        d[(t[0], t[1], t[2])].append(t[3])
    return d
h, b = load(sys.argv[1]), load(sys.argv[2])
print("calls: head %d base %d; keys head %d base %d; keys only head %d only base %d" % (sum(map(len, h.values())), sum(map(len, b.values())), len(h), len(b), len(h.keys() - b.keys()), len(b.keys() - h.keys())))
same = bits = 0; moved = collections.Counter(); ex = {}
for k in h.keys() & b.keys():
    for x, y in zip(sorted(h[k]), sorted(b[k])):
        if x == y: same += 1
        elif cls(k[1], x) == cls(k[1], y): bits += 1
        else:
            key = (k[1], cls(k[1], y), cls(k[1], x)); moved[key] += 1; ex.setdefault(key, k[0])
    if len(h[k]) != len(b[k]): moved[(k[1], "count %d" % len(b[k]), "count %d" % len(h[k]))] += 1; ex.setdefault((k[1], "count %d" % len(b[k]), "count %d" % len(h[k])), k[0])
print("identical %d; same verdict other bits %d; verdict moved %d" % (same, bits, sum(moved.values())))
for (door, y, x), n in sorted(moved.items(), key=lambda z: -z[1]): print("  %3d %-6s base[%s] -> head[%s]   e.g. %s" % (n, door, y, x, ex[(door, y, x)]))
only = collections.Counter((k[0], k[1]) for k in h.keys() ^ b.keys())
for k, n in only.most_common(8): print("  unmatched", n, k)
