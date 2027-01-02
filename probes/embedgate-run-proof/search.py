# ruff: noqa: S311 (a seeded search, nothing secret)
import math
import os
import random
import subprocess
import sys
import time

seed = int(sys.argv[1])
T = float(sys.argv[2])
random.seed(seed)


def run(p, cap):
    q = mk(p)
    if q is None:
        return 9e9
    env = dict(os.environ, **{k: repr(v) for k, v in q.items()}, M=str(int(cap)))
    try:
        o = subprocess.run(
            [sys.argv[3]], env=env, capture_output=True, text=True, timeout=60
        ).stdout
    except subprocess.TimeoutExpired:
        return 9e9
    if "reads" not in o:
        return 9e9
    n = int(o.split("reads ")[1].split()[0])
    return n if "over" not in o else 9e9


R = dict(
    W=(8, 500, 1),
    CR=(1.05, 12, 1),
    Q=(3e-4, 0.05, 1),
    L=(3e-4, 0.5, 1),
    X=(-1.2, 1.2, 0),
    RR=(0.701, 1.4, 0),
    RZ=(-1.6, 1.6, 0),
    RY=(-1.6, 1.6, 0),
    Y=(-0.5, 0.5, 0),
    Z1=(-0.95, 0.95, 0),
    Z2=(-0.95, 0.95, 0),
    Z3=(-0.95, 0.95, 0),
    K0=(0.03, 0.17, 1),
    K1=(0.03, 0.17, 1),
    S=(0, 1, 0),
)


def roots(cr):
    def f(t):
        return t * (1 - t) * (1 - 2 * t)

    lv = 0.0962250 / cr

    def rt(lo, hi):
        for _ in range(60):
            m = 0.5 * (lo + hi)
            if f(m) < lv:
                lo = m
            else:
                hi = m
        return 0.7 * (lo + hi) - 0.7

    top = 0.5 - 0.5 / 3**0.5
    return rt(0, top), rt(0.5, top)


def mk(p):
    w = p["W"] * 1e-6 / p["L"]
    if w > 3 or p["Q"] * p["L"] * 0.7 < 1.2e-5:
        return None
    r, _ = roots(p["CR"])
    q = dict(
        W=w,
        C=w * 2 / 0.0962251 * p["CR"],
        Q=-p["Q"],
        L=p["L"],
        X=p["X"],
        R=p["RR"],
        RZ=p["RZ"],
        RY=p["RY"],
        Y=p["Y"] * p["L"],
        EPS=1e-6,
        Z1=p["Z1"],
        Z2=p["Z2"],
        Z3=p["Z3"],
        K1=p["K1"],
        K0=p["K0"],
        E=0.67,
        EZ=0.67,
    )
    if r + 0.7 <= 0.17 and p["S"] < 0.5:
        q["K0"] = 9.0
        q["Z1"] = 0.67
    elif p["K0"] > r + 0.7 - 0.01:
        return None
    return q


def rnd():
    return {
        k: (
            math.exp(random.uniform(math.log(a), math.log(b)))
            if by_log
            else random.uniform(a, b)
        )
        for k, (a, b, by_log) in R.items()
    }


best = (9e9, None)
t0 = time.time()
while time.time() - t0 < T:
    s0 = dict(
        W=random.choice([20, 60]),
        CR=random.choice([1.15, 1.5, 3.0]),
        Q=0.002,
        L=0.0165,
        X=-0.35,
        RR=0.98,
        RZ=0.0,
        RY=0.0,
        Y=0.0,
        Z1=0.9,
        Z2=-0.95,
        Z3=0.95,
        K0=0.12,
        K1=0.15,
        S=0.2,
    )
    cur = (9e9, s0)
    for p in [s0] + [
        {k: (s0[k] if random.random() < 0.7 else v) for k, v in rnd().items()}
        for _ in range(12)
    ]:
        n = run(p, min(cur[0], 1000000))
        if n < cur[0]:
            cur = (n, p)
    fails = 0
    while fails < 120 and time.time() - t0 < T:
        p = dict(cur[1])
        for k in random.sample(list(R), random.choice([1, 2, 3])):
            a, b, by_log = R[k]
            s = random.choice([0.3, 0.08, 0.02])
            v = (
                p[k] * math.exp(random.gauss(0, s * 2))
                if by_log
                else p[k] + random.gauss(0, s * (b - a))
            )
            p[k] = min(b, max(a, v))
        n = run(p, min(cur[0] * 1.01, 1000000))
        if n < cur[0]:
            cur = (n, p)
            fails = 0
        else:
            fails += 1
    if cur[0] < best[0]:
        best = cur
        print(
            best[0],
            " ".join(f"{k}={v:.8g}" for k, v in mk(best[1]).items()),
            flush=True,
        )
