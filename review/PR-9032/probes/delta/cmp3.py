import sys, collections
R = sys.argv[1]; A, B = sys.argv[2], sys.argv[3]
def load(w, f):
    d = {}
    for line in open(f"{R}/out-{w}-{f}.txt"):
        p = line.rstrip("\n").split("\t")
        d[p[0]] = dict(x.split("=", 1) for x in p[1:])
    return d
def decided(v): return v in ("E+", "E-", "Out", "In") or v.startswith("Ok(")
for fam in sys.argv[4:]:
    b, h = load(A, fam), load(B, fam)
    keys = [k for k in b if k in h]
    tally = collections.Counter(); ex = {}
    for k in keys:
        gap, plain, turn, ln = (float(h[k][x]) for x in ("gap","plain","turn","len"))
        for door in ("props", "loc+", "loc-"):
            bv, hv = b[k][door].split(","), h[k][door].split(",")
            for i, (x, y) in enumerate(zip(bv, hv)):
                if x == y: cls = "same:" + ("dec" if decided(x) else "ref")
                elif decided(x) and decided(y): cls = "SIDE-CHANGED"
                elif decided(x):
                    why = "gap<=1" if gap<=1 else "plain<=1" if plain<=1 else "turn<=1" if turn<=1 else "len<=1" if ln<=1 else "UNEXPLAINED"
                    cls = f"dec->ref {y} [{why}]"
                elif decided(y): cls = "REF->DEC"
                else: cls = "refkind"
                tally[(door, cls)] += 1
                ex.setdefault((door,cls), f"{k} {x}->{y} gap={gap:.3g} plain={plain:.3g} turn={turn:.3g} len={ln:.3g}")
    print("==", fam, len(keys))
    for key in sorted(tally): print("  ", key, tally[key], ("   e.g. "+ex[key][:150]) if ("UNEXPL" in key[1] or "SIDE" in key[1] or "REF->" in key[1]) else "")
