import sys, collections
R = sys.argv[1]
def load(w, f):
    d = {}
    for line in open(f"{R}/out-{w}-{f}.txt"):
        p = line.rstrip("\n").split("\t")
        rec = dict(x.split("=", 1) for x in p[1:])
        d[p[0]] = rec
    return d
def decided(v): return v in ("E+", "E-", "Out", "In") or v.startswith("Ok(")
for fam in ["lens", "wedge", "horn", "poly"]:
    b, h = load("base", fam), load("head", fam)
    assert b.keys() == h.keys()
    tally = collections.Counter(); ex = collections.defaultdict(list)
    for k in b:
        gap, turn, plain, ln = (float(h[k][x]) for x in ("gap", "turn", "plain", "len"))
        for door in ("props", "loc+", "loc-"):
            bv, hv = b[k][door].split(","), h[k][door].split(",")
            if len(bv) != len(hv):
                tally[(door, "ARITY")] += 1; ex[(door, "ARITY")].append(k); continue
            for i, (x, y) in enumerate(zip(bv, hv)):
                if x == y: tally[(door, "same:" + ("dec" if decided(x) else "ref"))] += 1; continue
                if decided(x) and decided(y): cls = "SIDE-CHANGED"
                elif decided(x):
                    if gap <= 1.0: cls = "dec->ref class1(gap<=esc)"
                    elif turn <= 1.0: cls = "dec->ref class2(gap>esc,turn<=esc)"
                    elif gap <= 1.05 or turn <= 1.05: cls = "dec->ref edge-of-band"
                    else: cls = "dec->ref UNEXPLAINED"
                elif decided(y): cls = "ref->dec"
                else: cls = "ref-kind-changed"
                tally[(door, cls)] += 1
                ex[(door, cls)].append(f"{k} [{i}] {x} -> {y} gap={gap:.3g} plain={plain:.3g} turn={turn:.3g} len={ln:.3g}")
    print("==", fam, len(b))
    for key in sorted(tally): print("  ", key, tally[key])
    for key in ex:
        if "UNEXPLAINED" in key[1] or "SIDE" in key[1] or "ref->dec" in key[1] or "ARITY" in key[1] or "edge" in key[1]:
            print("  --", key)
            for e in ex[key][:12]: print("     ", e)
