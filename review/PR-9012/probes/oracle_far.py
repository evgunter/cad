#!/usr/bin/env python3
"""Outside oracle for the far-chart probe: each f64 query's true distance (in
metres on the flat 1e3 sheet) from the exact rational trim curve, and its true side."""
import struct, sys
from collections import Counter
from mpmath import mp, mpf, sqrt

mp.dps = 60
A = mpf(1000)


def unhex(s):
    return [struct.unpack(">d", bytes.fromhex(h))[0] for h in s.split(",")]


KN = [0, 0, 0, mpf(1) / 2, 1, 1, 1]


def basis2(t):
    """Quadratic B-spline basis on KN, with first and second derivatives."""
    k = [mpf(x) for x in KN]
    n = 4
    span = 2 if t < k[3] else 3
    N = [[mpf(0)] * 6 for _ in range(3)]
    N[0][span] = mpf(1)
    for d in (1, 2):
        for i in range(6 - d):
            a = mpf(0)
            if k[i + d] != k[i]:
                a += (t - k[i]) / (k[i + d] - k[i]) * N[d - 1][i]
            if k[i + d + 1] != k[i + 1]:
                a += (k[i + d + 1] - t) / (k[i + d + 1] - k[i + 1]) * N[d - 1][i + 1]
            N[d][i] = a

    def der(d, order):
        if order == 0:
            return N[d]
        low = der(d - 1, order - 1)
        out = []
        for i in range(6 - d):
            a = mpf(0)
            if k[i + d] != k[i]:
                a += d / (k[i + d] - k[i]) * low[i]
            if k[i + d + 1] != k[i + 1]:
                a -= d / (k[i + d + 1] - k[i + 1]) * low[i + 1]
            out.append(a)
        return out

    return der(2, 0)[:n], der(2, 1)[:n], der(2, 2)[:n]


class Curve:
    def __init__(self, far, v0, v1, vlow, w, c):
        self.far = far
        self.v0, self.v1, self.vlow = mpf(v0), mpf(v1), mpf(vlow)
        self.w = [mpf(x) for x in w]
        pts = [(mpf(c[2 * i]), mpf(c[2 * i + 1])) for i in range(4)]
        self.P = [self.metres(p) for p in pts]

    def metres(self, p):
        """(near, far) in metres: near in [0, 1] is 1e3 m, far over the domain is 1e3 m."""
        near, far = (p[0], p[1]) if self.far == 1 else (p[1], p[0])
        return (near * A, (far - self.v0) * A / (self.v1 - self.v0))

    def jet(self, t):
        b = basis2(t)
        out = []
        H = []
        for o in range(3):
            W = sum(b[o][i] * self.w[i] for i in range(4))
            X = sum(b[o][i] * self.w[i] * self.P[i][0] for i in range(4))
            Y = sum(b[o][i] * self.w[i] * self.P[i][1] for i in range(4))
            H.append((X, Y, W))
        (X, Y, W), (X1, Y1, W1), (X2, Y2, W2) = H
        C = (X / W, Y / W)
        C1 = ((X1 - W1 * C[0]) / W, (Y1 - W1 * C[1]) / W)
        C2 = ((X2 - 2 * W1 * C1[0] - W2 * C[0]) / W, (Y2 - 2 * W1 * C1[1] - W2 * C[1]) / W)
        return C, C1, C2

    def distance(self, q, t):
        t = mpf(t)
        for _ in range(60):
            C, C1, C2 = self.jet(t)
            r = (C[0] - q[0], C[1] - q[1])
            g = r[0] * C1[0] + r[1] * C1[1]
            h = C1[0] ** 2 + C1[1] ** 2 + r[0] * C2[0] + r[1] * C2[1]
            dt = g / h
            t = min(max(t - dt, mpf(0)), mpf(1))
            if abs(dt) < mpf(10) ** -45:
                break
        C, _, _ = self.jet(t)
        return sqrt((C[0] - q[0]) ** 2 + (C[1] - q[1]) ** 2), t

    def far_at_near(self, near):
        lo, hi = mpf(0), mpf(1)
        for _ in range(190):
            mid = (lo + hi) / 2
            if self.jet(mid)[0][0] < near:
                lo = mid
            else:
                hi = mid
        return self.jet((lo + hi) / 2)[0][1]


def main(path):
    curves = {}
    tally = Counter()
    worst = []
    with open(path) as f:
        for line in f:
            t = line.split()
            if t[0] == "CURVE":
                kv = dict(x.split("=") for x in t[4:])
                curves[(t[1], t[2], t[3])] = Curve(
                    int(t[2]),
                    unhex(kv["v0"])[0],
                    unhex(kv["v1"])[0],
                    unhex(kv["vlow"])[0],
                    unhex(kv["w"]),
                    unhex(kv["c"]),
                )
            elif t[0] == "Q":
                key = (t[2], t[3], t[4])
                kv = dict(x.split("=") for x in t[5:8])
                got = t[8]
                c = curves[key]
                q = c.metres(tuple(mpf(x) for x in unhex(kv["q"])))
                eps = mpf(kv["eps"])
                d, tt = c.distance(q, unhex(kv["t"])[0])
                inside = q[1] < c.far_at_near(q[0])
                want = "In" if inside else "Out"
                k = d / eps
                if k < 1:
                    zone = "on(<eps)"
                elif k > 10:
                    zone = "clear(>Keps)"
                else:
                    zone = "band"
                if zone == "on(<eps)":
                    verdict = "ok-near" if got == "Near" else "WRONG-side-given-on-the-curve"
                elif zone == "clear(>Keps)":
                    verdict = (
                        "ok-side" if got == want else ("refused" if got == "Near" else "WRONG-side")
                    )
                else:
                    verdict = "band-" + ("near" if got == "Near" else ("side" if got == want else "WRONGside"))
                tally[(key[0], kv["eps"], zone, verdict)] += 1
                if "WRONG" in verdict:
                    worst.append((line.strip()[:60], mp.nstr(k, 8), got, want))
    for k in sorted(tally):
        print("\t".join(map(str, k)), tally[k])
    print("WRONG cases:", len(worst))
    for w in worst[:40]:
        print(w)


if __name__ == "__main__":
    main(sys.argv[1])
