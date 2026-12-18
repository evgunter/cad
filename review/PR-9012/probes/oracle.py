#!/usr/bin/env python3
"""Outside oracle for the incidence probe: the true distance from each f64
query to the exact (rational-data) NURBS patch, in 50-digit arithmetic."""
import struct, sys
from mpmath import mp, mpf, matrix, lu_solve, sqrt

mp.dps = 50


def unhex(s):
    return [struct.unpack(">d", bytes.fromhex(h))[0] for h in s.split(",")]


def basis(knots, p, u):
    """Value and first two derivatives of every B-spline basis function at u (mp)."""
    n = len(knots) - p - 1
    k = [mpf(x) for x in knots]
    # degree 0
    span = None
    for i in range(len(k) - 1):
        if k[i] <= u < k[i + 1]:
            span = i
    if span is None:
        span = max(i for i in range(len(k) - 1) if k[i] < k[i + 1])
    N = [[mpf(0)] * (len(k) - 1) for _ in range(p + 1)]
    N[0][span] = mpf(1)
    for d in range(1, p + 1):
        for i in range(len(k) - d - 1):
            a = mpf(0)
            if k[i + d] != k[i]:
                a += (u - k[i]) / (k[i + d] - k[i]) * N[d - 1][i]
            if k[i + d + 1] != k[i + 1]:
                a += (k[i + d + 1] - u) / (k[i + d + 1] - k[i + 1]) * N[d - 1][i + 1]
            N[d][i] = a

    def deriv(d, order):
        # derivative of degree-d basis, of the given order, as list
        if order == 0:
            return N[d][: len(k) - d - 1]
        lower = deriv(d - 1, order - 1)
        out = []
        for i in range(len(k) - d - 1):
            a = mpf(0)
            if k[i + d] != k[i]:
                a += d / (k[i + d] - k[i]) * lower[i]
            if k[i + d + 1] != k[i + 1]:
                a -= d / (k[i + d + 1] - k[i + 1]) * lower[i + 1]
            out.append(a)
        return out

    return deriv(p, 0)[:n], deriv(p, 1)[:n], deriv(p, 2)[:n]


class Patch:
    def __init__(self, line):
        t = line.split()
        self.id = int(t[1])
        self.pu, self.pv, self.nu, self.nv = map(int, t[2:6])
        kv = dict(x.split("=") for x in t[6:])
        self.ku, self.kv = unhex(kv["ku"]), unhex(kv["kv"])
        self.w = [mpf(x) for x in unhex(kv["w"])]
        c = unhex(kv["c"])
        self.c = [[mpf(c[3 * i + k]) for k in range(3)] for i in range(len(c) // 3)]

    def jet(self, u, v):
        """S, Su, Sv, Suu, Suv, Svv."""
        bu = basis(self.ku, self.pu, u)
        bv = basis(self.kv, self.pv, v)
        # homogeneous sums A (3-vector) and W for each derivative order pair
        def acc(a, b):
            A = [mpf(0)] * 3
            W = mpf(0)
            for i in range(self.nu):
                if bu[a][i] == 0:
                    continue
                for j in range(self.nv):
                    if bv[b][j] == 0:
                        continue
                    idx = i * self.nv + j
                    f = bu[a][i] * bv[b][j] * self.w[idx]
                    W += f
                    for k in range(3):
                        A[k] += f * self.c[idx][k]
            return A, W

        A, W = acc(0, 0)
        Au, Wu = acc(1, 0)
        Av, Wv = acc(0, 1)
        Auu, Wuu = acc(2, 0)
        Auv, Wuv = acc(1, 1)
        Avv, Wvv = acc(0, 2)
        S = [A[k] / W for k in range(3)]
        Su = [(Au[k] - Wu * S[k]) / W for k in range(3)]
        Sv = [(Av[k] - Wv * S[k]) / W for k in range(3)]
        Suu = [(Auu[k] - 2 * Wu * Su[k] - Wuu * S[k]) / W for k in range(3)]
        Suv = [(Auv[k] - Wu * Sv[k] - Wv * Su[k] - Wuv * S[k]) / W for k in range(3)]
        Svv = [(Avv[k] - 2 * Wv * Sv[k] - Wvv * S[k]) / W for k in range(3)]
        return S, Su, Sv, Suu, Suv, Svv

    def distance(self, q, u, v):
        """Newton on the foot from (u, v); the distance at the foot."""
        q = [mpf(x) for x in q]
        u, v = mpf(u), mpf(v)
        dot = lambda a, b: sum(x * y for x, y in zip(a, b))
        for _ in range(8):
            S, Su, Sv, Suu, Suv, Svv = self.jet(u, v)
            r = [S[k] - q[k] for k in range(3)]
            g = [dot(r, Su), dot(r, Sv)]
            H = [
                [dot(Su, Su) + dot(r, Suu), dot(Su, Sv) + dot(r, Suv)],
                [dot(Su, Sv) + dot(r, Suv), dot(Sv, Sv) + dot(r, Svv)],
            ]
            det = H[0][0] * H[1][1] - H[0][1] * H[1][0]
            du = (H[1][1] * g[0] - H[0][1] * g[1]) / det
            dv = (H[0][0] * g[1] - H[1][0] * g[0]) / det
            u, v = u - du, v - dv
            u = min(max(u, mpf(self.ku[0])), mpf(self.ku[-1]))
            v = min(max(v, mpf(self.kv[0])), mpf(self.kv[-1]))
            if abs(du) + abs(dv) < mpf(10) ** -40:
                break
        S = self.jet(u, v)[0]
        return sqrt(sum((S[k] - q[k]) ** 2 for k in range(3)))


def main(path, out):
    patches = {}
    with open(path) as f, open(out, "w") as o:
        for line in f:
            if line.startswith("PATCH"):
                p = Patch(line)
                patches[p.id] = p
            elif line.startswith("CASE"):
                head, _, text = line.partition(" | ")
                t = head.split()
                cid, pid = int(t[1]), int(t[2])
                kv = dict(x.split("=") for x in t[3:8])
                kind = t[8]
                u, v = unhex(kv["u"])[0], unhex(kv["v"])[0]
                q = unhex(kv["q"])
                eps = float(kv["eps"])
                d = patches[pid].distance(q, u, v)
                o.write(
                    f"{cid}\t{pid}\t{eps:e}\t{kv['m']}\t{mp.nstr(d / eps, 12)}\t{kind}\t{text.strip()[:200]}\n"
                )


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
