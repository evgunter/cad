"""Compare two `rvh sweep` outputs, a line a step: refusals, faces, edges, volumes, pads, stops."""
import re, sys
def read(p):
    out = {}
    for l in open(p):
        f = [x.strip() for x in l.rstrip("\n").split(" | ")]
        if len(f) >= 3: out[f[0]] = f
    return out
a, b = read(sys.argv[1]), read(sys.argv[2])
norm = lambda s: re.sub(r"Key\(\d+v\d+\)|\d+v\d+|[-+]?\d+\.\d+(e[-+]?\d+)?|\b\d+\b", "#", s)
n = dict(same=0, vol=0, edges=0, stop=0, newref=0, goneref=0, diffref=0, apart=0, wider=0, refused=0, only=0, faces=0)
tb = th = 0.0
for k in a.keys() | b.keys():
    if k not in a or k not in b:
        n["only"] += 1; print("ONLY", "base" if k in a else "head", k, (a.get(k) or b.get(k))[1][:140]); continue
    x, y = a[k], b[k]
    tb += float(x[-1].split()[0]); th += float(y[-1].split()[0])
    ox, oy = x[1].startswith("ok"), y[1].startswith("ok")
    if not ox or not oy:
        if ox and not oy: n["newref"] += 1; print("NEW REFUSAL", k, y[1][:300])
        elif oy and not ox: n["goneref"] += 1; print("REFUSAL GONE", k, x[1][:200])
        else:
            n["refused"] += 1
            if norm(x[1]) != norm(y[1]): n["diffref"] += 1; print("OTHER REFUSAL", k, "\n   ", x[1][:220], "\n   ", y[1][:220])
        continue
    if x[1] == y[1] and x[2] == y[2]: n["same"] += 1; continue
    fx, fy = x[1].split(), y[1].split()
    if fx[1] != fy[1]: n["faces"] += 1; print("FACES", k, x[1], y[1])
    if fx[2] != fy[2]: n["edges"] += 1; print("EDGES", k, x[1], "->", y[1])
    if "unmeasured" in x[2] or "unmeasured" in y[2]: print("UNMEASURED", k, x[2][:150], "->", y[2][:150]); continue
    vx, vy = x[2].split(), y[2].split()
    if vx[4] != vy[4]: n["stop"] += 1; print("STOP", k, x[2], "->", y[2])
    p, q = float(vx[1]), float(vy[1]); d = abs(float(vx[0]) - float(vy[0]))
    n["vol"] += 1
    if d > p + q + 1e-11: n["apart"] += 1; print("APART", k, x[2], y[2])
    if q > 1.5 * p + 1e-12: n["wider"] += 1; print("WIDER", k, f"{p:.2e} -> {q:.2e} {vx[4]} {vy[4]}")
print(len(a), len(b), n, f"op seconds {tb:.1f} -> {th:.1f}")
