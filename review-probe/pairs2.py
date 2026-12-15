import sys, os, re, collections
def load(d):
    out = collections.defaultdict(list)
    for fn in os.listdir(d):
        for line in open(os.path.join(d, fn), errors="replace"):
            p = line.rstrip("\n").split("\t", 3)
            if len(p) == 4 and p[2].startswith("pairs"): out[(p[0], p[1])].append((p[2], p[3]))
    return out
def norm(kind, x):
    if kind != "pairs": return ("ERR", x)
    body, rows = x.split(" ROWS ", 1)
    rws = ["Coincidence {" + r for r in rows.split("Coincidence {")[1:]]
    rowkey = []
    for r in rws:
        m = re.search(r"cell: (\w+\(\w+\([^)]*\)\))", r); mg = re.search(r"margin: (.*?), discharge", r)
        rowkey.append((m.group(1) if m else r, mg.group(1) if mg else ""))
    a, b = body.split("below:", 1)
    recs = set()
    for side, txt in (("above", a), ("below", b)):
        for m in re.finditer(r"cells: \[(.*?)\] \}, cites: Cites\(\[Decided\((\d+)\)\]\)", txt):
            recs.add((side, m.group(1), rowkey[int(m.group(2))]))
    return (frozenset(recs), frozenset(rowkey))
base, head = load(sys.argv[1]), load(sys.argv[2])
tot = same = order = content = 0
for key in sorted(set(base) & set(head)):
    pb, ph = base[key], head[key]
    if len(pb) != len(ph): print("COUNT", key, len(pb), len(ph)); continue
    for i, (x, y) in enumerate(zip(pb, ph)):
        tot += 1
        if x == y: same += 1; continue
        nx, ny = norm(*x), norm(*y)
        if nx == ny: order += 1; continue
        content += 1
        print("CONTENT", key, "split#", i)
        if nx[0] != "ERR" and ny[0] != "ERR":
            print("   base-only records:", sorted(nx[0] - ny[0])); print("   head-only records:", sorted(ny[0] - nx[0]))
            print("   base-only rows:", sorted(nx[1] - ny[1])); print("   head-only rows:", sorted(ny[1] - nx[1]))
        else: print("  ", x[1][:300], "||", y[1][:300])
print("splits compared", tot, "identical", same, "order-only", order, "content", content)
