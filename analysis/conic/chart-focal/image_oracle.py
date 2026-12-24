# 60-digit distance between the stored focal image's chart point and the stored carrier, per IMAGE/CONEDATA pair
# (cone: apex parsed, axis z, u_ref x, half-angle 0.5). The slant is read exactly from the carrier's height,
# so the number is the azimuth's own miss: u0, t0, beta and sense as stored, every double parsed exactly.
import sys
import re
from mpmath import mp, mpf, cos, sin, sqrt, atan2

mp.dps = 60
num = r"(-?[0-9.]+(?:e-?[0-9]+)?)"
img = {}
for line in open(sys.argv[1]):
    key = re.search(r"far=(\S+) delta=(\S+)", line).groups()
    if line.startswith("IMAGE"):
        img[key] = {
            k: mpf(float(re.search(k + r"=(\S+)", line).group(1)))
            for k in ["u0", "t0", "beta", "sense"]
        }
    if not line.startswith("CONEDATA") or key not in img:
        continue
    img_row = img[key]
    ax, ay, az = [
        mpf(float(x)) for x in re.search(r"apex=(\S+) (\S+) (\S+) ", line).groups()
    ]
    t0s, t1s = [mpf(float(x)) for x in re.search(r"T (\S+) (\S+)", line).groups()]

    def vec(name, line=line):
        m = re.search(
            name + r", \w+\(\w+ \{ x: %s, y: %s, z: %s \}" % (num, num, num), line
        )
        return [mpf(float(x)) for x in m.groups()]

    S, N, U, PH = vec("Anchor"), vec("Axis"), vec("URef"), vec("Phase")
    a = mpf(float(re.search(r"SemiU, Held\(%s\)" % num, line).group(1)))
    b = mpf(float(re.search(r"SemiV, Held\(%s\)" % num, line).group(1)))
    n, u = [float(x) for x in N], [float(x) for x in U]
    V = [
        mpf(x)
        for x in [
            n[1] * u[2] - n[2] * u[1],
            n[2] * u[0] - n[0] * u[2],
            n[0] * u[1] - n[1] * u[0],
        ]
    ]
    al = mpf(0.5)
    worst = mpf(0)
    for i in range(401):
        t = t0s + (t1s - t0s) * i / 400
        k = cos(t) - PH[0]
        s = sin(t) - PH[1]
        C = [S[j] + U[j] * a * k + V[j] * b * s for j in range(3)]
        v = (C[2] - az) / cos(al)
        E = t - img_row["t0"]
        lead = atan2(img_row["beta"] * sin(E), 1 - img_row["beta"] * cos(E))
        uu = img_row["u0"] + img_row["sense"] * (E + 2 * lead)
        P = [ax + cos(uu) * sin(al) * v, ay + sin(uu) * sin(al) * v, az + cos(al) * v]
        worst = max(worst, sqrt(sum((P[j] - C[j]) ** 2 for j in range(3))))
    print(
        "far",
        key[0],
        "delta",
        key[1],
        "a=%.3e" % float(a),
        "image miss %.3e" % float(worst),
    )
