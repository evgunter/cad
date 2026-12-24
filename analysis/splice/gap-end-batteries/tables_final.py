"""The PR's first tables by ε row, and the 864-arc battery by start class.

usage: python3 tables_final.py, beside the files `analyze_final.py` reads.
"""

import collections

from analyze_final import load, lying_rows

EPS = ["1e-8", "1e-9", "1e-12"]


def eps(x):
    return EPS[x[2] // 24] if x[1] == "E" else EPS[x[2] % 3]


def oldcls(x):
    """The verdict by the judge before C5's gap-end rule: wrong only on a reason other than an unowned end."""
    if x[3] != "WRONG":
        return x[3]
    reasons = x[4][6:].split("; ")
    return "WRONG" if any("unowned" not in r for r in reasons) else "OK"


def main():
    m_all, h12_all, h_all = load("main"), load("head12b"), load("head4")
    lying, _ = lying_rows(m_all)
    print("R2 battery, in-box filter not applied; lying rows set aside")
    for e in [*EPS, "all"]:
        c = collections.Counter()
        for m, h12, h in zip(m_all, h12_all, h_all, strict=True):
            if m[1] != "R" or (m[1], m[2]) in lying or (e != "all" and eps(m) != e):
                continue
            c[(oldcls(m), m[3], h12[3], h[3])] += 1
        print(e, sum(c.values()))
        for k, n in sorted(c.items(), key=lambda kv: -kv[1]):
            print("   main(old judge %s, new %s) -> items1-2 %s -> unit %s : %d" % (*k, n))
    print("864 battery by start class and eps")
    for e in EPS:
        for sc in ["off", "gap", "on"]:
            c = collections.Counter()
            for m, h in zip(m_all, h_all, strict=True):
                if m[1] != "E" or eps(m) != e or m[5][0] != sc:
                    continue
                c[("main", m[3])] += 1
                c[("head", h[3])] += 1
                c[("mainold", oldcls(m))] += 1
            if sum(c.values()):
                print(e, sc, dict(c))


if __name__ == "__main__":
    main()
