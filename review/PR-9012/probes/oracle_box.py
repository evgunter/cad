#!/usr/bin/env python3
"""Outside oracle for the interval box probe: does a member curve of the
enclosure leave the box of a piece halved n levels? Exact rationals."""
import struct, sys
from fractions import Fraction as F
from math import comb


def unhex(s):
    return [struct.unpack(">d", bytes.fromhex(h))[0] for h in s.split(",")]


def bezier(ctrl, w, t):
    n = len(w) - 1
    X = Y = W = F(0)
    for i in range(n + 1):
        b = comb(n, i) * t**i * (1 - t) ** (n - i) * w[i]
        W += b
        X += b * ctrl[i][0]
        Y += b * ctrl[i][1]
    return X / W, Y / W


def main(path):
    img = None
    worst = {}
    count = 0
    escaped = 0
    with open(path) as f:
        for line in f:
            t = line.split()
            if t[0] == "IMG":
                kv = dict(x.split("=") for x in t[3:])
                loc, hic = unhex(kv["loc"]), unhex(kv["hic"])
                low, hiw = unhex(kv["low"]), unhex(kv["hiw"])
                n = len(low)
                pts = lambda c: [(F(c[2 * i]), F(c[2 * i + 1])) for i in range(n)]
                lo_c, hi_c = pts(loc), pts(hic)
                lw, hw = [F(x) for x in low], [F(x) for x in hiw]
                alt = [lw[i] if i % 2 else hw[i] for i in range(n)]
                alt2 = [hw[i] if i % 2 else lw[i] for i in range(n)]
                mixc = [lo_c[i] if i % 2 else hi_c[i] for i in range(n)]
                members = [
                    (lo_c, lw), (hi_c, hw), (lo_c, hw), (hi_c, lw),
                    (lo_c, alt), (hi_c, alt), (mixc, alt2), (mixc, lw), (lo_c, alt2), (hi_c, alt2),
                ]
                width = max(abs(hic[i] - loc[i]) for i in range(len(loc)))
                wwidth = max(hiw[i] / low[i] - 1 for i in range(n))
                scale = max(abs(x) for x in loc)
                img = (t[1], members, width, wwidth, scale)
            elif t[0] == "BOX":
                bits = t[2]
                a, b = F(0), F(1)
                for ch in bits:
                    m = (a + b) / 2
                    a, b = (m, b) if ch == "1" else (a, m)
                u0, u1, v0, v1 = (F(x) for x in unhex(t[3]))
                case, members, width, wwidth, scale = img
                esc = F(0)
                for ctrl, w in members:
                    for tt in (a, b, (a + b) / 2, a + (b - a) / 3):
                        x, y = bezier(ctrl, w, tt)
                        esc = max(esc, u0 - x, x - u1, v0 - y, y - v1)
                count += 1
                key = (f"{width:.0e}", f"{wwidth:.0e}", len(bits))
                if esc > 0:
                    escaped += 1
                rel = float(esc) / scale
                if rel > worst.get(key, (0, 0, ""))[0]:
                    worst[key] = (rel, float(esc), case + ":" + bits[:12])
            elif t[0].startswith("NO"):
                print(line.strip()[:80])
    print(f"boxes {count}, with a member point outside {escaped}")
    print("ctrl-width  w-width  levels   worst escape / scale   (chart units)  case")
    for k in sorted(worst):
        print(k, "%.3e" % worst[k][0], "%.3e" % worst[k][1], worst[k][2])


if __name__ == "__main__":
    main(sys.argv[1])
