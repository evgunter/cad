#!/usr/bin/env python3
"""The Gauss-Legendre constants of `geom-brep`'s `props/loop_area.rs`.

Prints, for each node count the table holds, every node at or above zero and
its weight, each as the `f64` nearest it and the `f64` nearest what that
leaves, in the table's order. The nodes are the roots of the Legendre
polynomial `P_n` and the weights `2(1 - x^2) / ((n + 1) P_{n+1}(x))^2`, taken at
70 digits. Run:

    python3 scripts/oracles/gauss_rule_mpmath.py
"""

from mpmath import cos, findroot, legendre, mp, mpf, pi

mp.dps = 70


def split(v):
    near = float(v)
    rest = float(v - mpf(near))
    # A root's own error is no part of a constant that is an f64.
    return near, rest if abs(rest) > 1e-50 else 0.0


for n in (1, 2, 3, 4, 5, 6, 8, 10):
    print(f"{n} nodes")
    for i in range((n + 1) // 2, 0, -1):
        start = cos(pi * (mpf(i) - mpf(1) / 4) / (n + mpf(1) / 2))
        x = mpf(0) if 2 * i == n + 1 else findroot(lambda t, n=n: legendre(n, t), start)
        w = 2 * (1 - x**2) / ((n + 1) * legendre(n + 1, x)) ** 2
        print(f"    node {split(x)}, weight {split(w)}")
