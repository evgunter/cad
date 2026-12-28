"""High-precision check of the sections that review_11968_sections prints."""
import json, sys
from collections import defaultdict
from mpmath import mp, mpf, sqrt, atan2, sin, cos
mp.dps = 40
V = lambda v: [mpf(x) for x in v]
dot = lambda a, b: sum(x * y for x, y in zip(a, b))
sub = lambda a, b: [x - y for x, y in zip(a, b)]
mul = lambda a, s: [x * s for x in a]
add = lambda a, b: [x + y for x, y in zip(a, b)]
nrm = lambda a: sqrt(dot(a, a))
unit = lambda a: mul(a, 1 / nrm(a))
stat = defaultdict(list)
for l in sys.stdin:
    d = json.loads(l)
    q, n, o, k, u = (V(d[x]) for x in ("q", "n", "o", "k", "u"))
    n, k = unit(n), unit(k)
    u = unit(sub(u, mul(k, dot(u, k))))
    v = [k[1]*u[2]-k[2]*u[1], k[2]*u[0]-k[0]*u[2], k[0]*u[1]-k[1]*u[0]]
    a, b = mpf(d["a"]), mpf(d["b"])
    def off(p):
        p = V(p); w = sub(p, o)
        X, Y = dot(w, u) / a, dot(w, v) / b
        # to first order the distance: Q/|grad Q|
        wall = abs((X*X + Y*Y - 1) / (2 * sqrt((X/a)**2 + (Y/b)**2)))
        return max(wall, abs(dot(sub(p, q), n)))
    near = max(off(p) for p in d["near"]); far = max(off(p) for p in d["all"])
    c = dot(k, n)
    A = sub(mul(u, a), mul(k, a*dot(u, n)/c)); B = sub(mul(v, b), mul(k, b*dot(v, n)/c))
    ap, sk = dot(A, A) - dot(B, B), 2 * dot(A, B)
    s = 1 if ap >= 0 else -1
    th = atan2(sk * s, abs(ap)) / 2
    first = add(mul(A, cos(th)), mul(B, sin(th)))
    agree = dot(unit(first), unit(V(d["first"])))
    second = sub(mul(B, cos(th)), mul(A, sin(th)))
    sizes = max(abs(mpf(d["x"]) / nrm(first) - 1), abs(mpf(d["y"]) / nrm(second) - 1))
    stored_n = dot(unit(V(d["cn"])), n)
    # travel: from eval(-) to eval(+) about n
    al = "all"; P = [V(p) for p in d[al]]
    e1, e2 = sub(P[4], P[0]), sub(P[8], P[4])
    cr = [e1[1]*e2[2]-e1[2]*e2[1], e1[2]*e2[0]-e1[0]*e2[2], e1[0]*e2[1]-e1[1]*e2[0]]
    turn = dot(cr, n) > 0
    long = max(d["x"], d["y"])
    lean = "first long" if d["x"] >= d["y"] else "first short"
    stat[(d["kind"], lean, "c+" if c > 0 else "c-")].append((float(near), float(far)/long, float(1-agree), float(sizes), turn and stored_n > 0, d["tag"]))
for key, rows in sorted(stat.items()):
    print(key, len(rows))
    for i, name in enumerate(["near miss", "far miss/long", "1-cos(first, true)", "semi-axes rel"]):
        w = sorted(rows, key=lambda r: -r[i]); print(f"   {name}: worst {w[0][i]:.2e} median {w[len(w)//2][i]:.2e}  [{w[0][5]}]")
    print("   turned the wrong way:", sum(not r[4] for r in rows))
