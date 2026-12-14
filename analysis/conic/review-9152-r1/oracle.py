import sys
from mpmath import mp, mpf, sin, sqrt

mp.dps = 60


def V(xs):
    return [mpf(float(x)) for x in xs]


worst = (0, None)
n = 0
bad = []
for line in open(sys.argv[1]):
    if "ORACLE" not in line:
        continue
    line = line[line.index("ORACLE") :]
    parts = [p.strip() for p in line.split("|")]
    head = parts[0]
    d = {}
    for p in parts[1:]:
        k, *xs = p.split()
        d[k] = V(xs)
    S, U, Vv = d["S"], d["U"], d["V"]
    a, b = d["ab"]
    origin, PU, PV = d["origin"], d["PU"], d["PV"]
    hu, pu, qu = d["FU"]
    hv, pv, qv = d["FV"]
    t0, t1 = d["T"]
    env = d["ENV"][0]
    sup = mpf(0)
    inplane = mpf(0)
    N = 400
    # plane normal (stored) for the carrier's own off-plane distance
    for i in range(N + 1):
        t = t0 + (t1 - t0) * i / N
        k = -2 * sin(t / 2) ** 2
        s = sin(t)
        C = [S[j] + U[j] * a * k + Vv[j] * b * s for j in range(3)]
        fu = hu + pu * k + qu * s
        fv = hv + pv * k + qv * s
        ident = [origin[j] + PU[j] * fu + PV[j] * fv for j in range(3)]
        dist = sqrt(sum((ident[j] - C[j]) ** 2 for j in range(3)))
        sup = max(sup, dist)
    n += 1
    ratio = sup / env
    if ratio > worst[0]:
        worst = (ratio, head)
    if sup > env:
        bad.append((head, float(sup), float(env)))
    if "--all" in sys.argv:
        print(head, "true_sup=%.3e env=%.3e" % (float(sup), float(env)))
print("rows", n, "worst true_sup/env = %.4f at %s" % (float(worst[0]), worst[1]))
print("UNSOUND rows:", len(bad))
for x in bad[:20]:
    print("  ", x)
