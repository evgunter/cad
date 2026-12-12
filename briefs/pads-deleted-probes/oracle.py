#!/usr/bin/env python3
"""Exact oracle for the review probes' logs (families A, B, C).

Each stored f64 is taken as the exact number it is; a stored axis is
read as its direction (normalised exactly). Margins are evaluated at 60
digits from the geometric definitions, and each logged decision is held
against the band: a decision is WRONG where the exact margin is past
K*eps and the code read Zero or the other sign, or within eps and the
code read a definite sign.
"""
import re
import struct
import sys
from collections import Counter

from mpmath import mp, mpf, sqrt, sin, cos, fabs

mp.dps = 60


def f(h):
    return mpf(struct.unpack(">d", bytes.fromhex(h))[0])


def vec(s):
    return [f(x) for x in s.split()]


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def sub(a, b):
    return [x - y for x, y in zip(a, b)]


def scale(a, k):
    return [x * k for x in a]


def norm(a):
    return sqrt(dot(a, a))


def unit(a):
    return scale(a, 1 / norm(a))


def judge(m, sign, eps, keps):
    """None where the decision is allowed, else a description."""
    if fabs(m) >= keps:
        want = "Positive" if m > 0 else "Negative"
        if sign != want:
            return f"exact {mp.nstr(m, 6)} past K*eps, read {sign}"
    elif fabs(m) <= eps:
        if sign != "Zero":
            return f"exact {mp.nstr(m, 6)} within eps, read {sign}"
    return None


def family_a(p, eps, keps):
    apex, axis, alpha, c, r = vec(p[0]), unit(vec(p[1])), f(p[2]), vec(p[3]), f(p[4])
    w = sub(c, apex)
    h = dot(w, axis)
    across = sub(w, scale(axis, h))
    rho = norm(across)
    e = scale(across, 1 / rho) if rho > 0 else [mpf(0)] * 3
    rows = {"kc_sphere_on_axis": [rho], "kc_apex_on_partner": [norm(w) - r]}
    tang = []
    for side in (1, -1):
        v = [cos(alpha) * a + side * sin(alpha) * b for a, b in zip(axis, e)]
        tang.append(norm(sub(w, scale(v, dot(w, v)))) - r)
    rows["kc_sphere_tangency"] = tang
    rows["kc_sphere_between_nappes"] = [rho * cos(alpha) - fabs(h) * sin(alpha)]
    return rows


def family_b(p, eps, keps):
    center, axis, big, small, c, rs = vec(p[0]), unit(vec(p[1])), f(p[2]), f(p[3]), vec(p[4]), f(p[5])
    q = sub(c, center)
    h = dot(q, axis)
    rho = norm(sub(q, scale(axis, h)))
    levels = [small + rs, fabs(small - rs)]
    gap = min(
        fabs(d - lv)
        for d in (sqrt((rho - big) ** 2 + h * h), sqrt((rho + big) ** 2 + h * h))
        for lv in levels
    )
    return {"st_coaxial": [rho], "st_critical_gap": [gap]}


def family_c(p, eps, keps):
    center, axis, big, small, apex = vec(p[0]), unit(vec(p[1])), f(p[2]), f(p[3]), vec(p[4])
    q = sub(apex, center)
    h = dot(q, axis)
    s = norm(sub(q, scale(axis, h)))
    return {"kt_apex_on_torus": [sqrt((s - big) ** 2 + h * h) - small]}


FAMILIES = {"A": (family_a, 5), "B": (family_b, 6), "C": (family_c, 5)}


VERBOSE = len(sys.argv) > 2


def main(path):
    seen, wrong, esc, errs, worst = Counter(), [], Counter(), {}, []
    for line in open(path):
        parts = line.rstrip("\n").split("\t")
        fam, eps, keps = parts[0], mpf(parts[1]), mpf(parts[2])
        fn, n = FAMILIES[fam]
        rows = fn(parts[3 : 3 + n], eps, keps)
        used = Counter()
        finals = []  # [base, idx, sign] in order; a floor row replaces its far row's sign
        for item in parts[3 + n].split(","):
            if not item:
                continue
            name, sign = item.split(":")
            if name == "ESC":
                ename, _, val = sign.partition("=")
                esc[(fam, ename)] += 1
                ebase = ename.removesuffix("_floor")
                # the decision that escalated is a refusal, not a verdict
                for k in range(len(finals) - 1, -1, -1):
                    if finals[k][0] == ebase:
                        del finals[k]
                        break
                mm = re.search(r"Value\(([-+0-9.e]+)", val)
                if ename in rows and mm:
                    got = mpf(float(mm.group(1)))
                    err = min(fabs(got - m) for m in rows[ename])
                    errs.setdefault((fam, ename), []).append(err)
                    worst.append((err, fam, parts[-1]))
                continue
            base = name.removesuffix("_floor")
            if base not in rows:
                continue
            if name.endswith("_floor"):
                for k in range(len(finals) - 1, -1, -1):
                    if finals[k][0] == base:
                        finals[k][2] = sign
                        break
                continue
            finals.append([base, used[base], sign])
            used[base] += 1
        outcome = []
        for base, idx, sign in finals:
            if idx >= len(rows[base]):
                continue
            seen[(fam, base)] += 1
            bad = judge(rows[base][idx], sign, eps, keps)
            outcome.append(f"{base}={sign}")
            if bad:
                wrong.append((fam, base, bad, line.strip()))
        if VERBOSE:
            ms = {k: [mp.nstr(x, 5) for x in v] for k, v in rows.items()}
            print("POSE", parts[-1], parts[3 + n - 1].split()[-1], "exact", ms, "final", outcome or "REFUSED", "raw", parts[3 + n])
    print("decisions judged:", dict(seen))
    print("escalations:", dict(esc))
    floor = mpf(16) * mpf(2) ** -53 * 1000
    for key, es in sorted(errs.items()):
        es.sort()
        print("  |f64 - exact| on escalated", key, "n", len(es), "median", mp.nstr(es[len(es) // 2] / floor, 3),
              "p99", mp.nstr(es[int(len(es) * 0.99)] / floor, 3), "max", mp.nstr(es[-1] / floor, 3), "(of the admission floor 16u*box)")
    worst.sort(reverse=True)
    for fam in sorted({w[1] for w in worst}):
        top = [w for w in worst if w[1] == fam][:12]
        print("  worst draws", fam, " ".join(f"{w[2]}:{mp.nstr(w[0] / floor, 3)}" for w in top))
    print("WRONG:", len(wrong))
    for w in wrong[:40]:
        print("  ", w[0], w[1], w[2])
        print("     ", w[3])


if __name__ == "__main__":
    main(sys.argv[1])
