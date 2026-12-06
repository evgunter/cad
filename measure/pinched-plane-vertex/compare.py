import re, sys, collections
def load(p):
    rows = collections.defaultdict(list)
    for l in open(p):
        if not l.startswith('TMPGATE'): continue
        m = re.match(r'TMPGATE test=(\S+) door=\S+ (\S+) solid=(\S+) faces=(\d+) verdict=(.*?) receipt=', l)
        t, sc, so, n, v = m.groups()
        kind = v.split('(')[0].split(' ')[0].split('{')[0]
        rows[t].append((sc, so, n, v))
    return rows
b, a = load(sys.argv[1]), load(sys.argv[2])
def kind(v): return re.split(r'[ ({]', v, 1)[0]
done = set(a) & set(b)
tot = collections.Counter(); totb = collections.Counter()
moves = []
for t in sorted(done):
    rb, ra = b[t], a[t]
    for x in rb: totb[kind(x[3])] += 1
    for x in ra: tot[kind(x[3])] += 1
    if len(rb) != len(ra):
        moves.append(f"{t}: ask count {len(rb)} -> {len(ra)}")
        continue
    for x, y in zip(rb, ra):
        if x != y:
            moves.append(f"{t} {x[0]} {x[1]} faces={x[2]}:\n   before {x[3][:300]}\n   after  {y[3][:300]}")
crosses_b = [(t,x) for t in done for x in b[t] if kind(x[3])=='Crosses']
crosses_a = [(t,x) for t in done for x in a[t] if kind(x[3])=='Crosses']
print("tests compared", len(done), "of before", len(b), "after", len(a))
print("before", dict(totb)); print("after ", dict(tot))
print("Crosses identical:", sorted(crosses_b)==sorted(crosses_a))
print("moves", len(moves)); print("\n".join(moves))
