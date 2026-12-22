import sys
import re
from mpmath import mp, mpf, cos, sin, sqrt

mp.dps = 60
num = r"(-?[0-9.]+(?:e-?[0-9]+)?)"
for line in open(sys.argv[1]):
    if "CONEDATA" not in line:
        continue
    delta = re.search(r"delta=(\S+)", line).group(1)
    t0, t1 = [mpf(float(x)) for x in re.search(r"T (\S+) (\S+)", line).groups()]

    def vec(name, line=line):
        m = re.search(
            name + r", \w+\(\w+ \{ x: %s, y: %s, z: %s \}" % (num, num, num), line
        )
        return [mpf(float(x)) for x in m.groups()]

    S, N, U, PH = vec("Anchor"), vec("Axis"), vec("URef"), vec("Phase")
    a = mpf(float(re.search(r"SemiU, Held\(%s\)" % num, line).group(1)))
    b = mpf(float(re.search(r"SemiV, Held\(%s\)" % num, line).group(1)))
    f = float
    # v_ref as f64 arithmetic gives it: axis x u_ref
    n, u = [f(x) for x in N], [f(x) for x in U]
    Vf = [
        n[1] * u[2] - n[2] * u[1],
        n[2] * u[0] - n[0] * u[2],
        n[0] * u[1] - n[1] * u[0],
    ]
    V = [mpf(x) for x in Vf]
    c0, s0 = PH[0], PH[1]
    al = mpf(0.5)
    worst = mpf(0)
    for i in range(801):
        t = t0 + (t1 - t0) * i / 800
        k = cos(t) - c0
        s = sin(t) - s0
        P = [S[j] + U[j] * a * k + V[j] * b * s for j in range(3)]
        rho = sqrt(P[0] ** 2 + P[1] ** 2)
        h = P[2] - 1
        d = abs(rho * cos(al) - h * sin(al))
        worst = max(worst, d)
    print(
        "delta",
        delta,
        "a=%.3e" % float(a),
        "max dist to cone over span = %.3e" % float(worst),
    )
