import collections

for e in ["1e-9", "1e-12"]:
    b = [line.rstrip("\n").split("\t") for line in open(f"base-{e}.tsv")]
    h = [line.rstrip("\n").split("\t") for line in open(f"head-{e}.tsv")]
    assert len(b) == len(h)
    moves = collections.Counter()
    ex = {}
    kinds = collections.Counter()
    for x, y in zip(b, h, strict=True):
        assert x[:3] == y[:3]
        kinds[x[0]] += 1
        if x[3] != y[3]:

            def cls(v):
                return "refuse" if v.startswith(("Escalated", "Err")) else "decided"

            key = (x[0], cls(x[3]) + "->" + cls(y[3]), x[3] + " -> " + y[3])
            moves[key] += 1
            ex.setdefault(key, x[1] + " exactgap=" + x[2])
    print(f"== eps {e}: {sum(kinds.values())} bodies", dict(kinds))
    for k, v in sorted(moves.items()):
        print(f"  {v:5d} {k[0]:14s} {k[1]:18s} {k[2]}\n        e.g. {ex[k]}")
