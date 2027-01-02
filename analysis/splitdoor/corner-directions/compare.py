"""compare.py <head.txt> <base.txt>: two runs of short_edges.rs, against each
other and against the closed form.

A cut is one operation at one plane. Every volume is checked against the convex
body's own, clipped by the plane, whatever the spline does within the band."""
import collections
import itertools
import math
import sys

PLANES = [(1, 0, 0), (1, 0.5, 0.2), (0.3, 1, 0), (-1, 0.4, 0.5)]
FIRST = ("straight", "hook")  # the 1,600 cuts of the first count


def load(path):
    out = {}
    for line in open(path):
        *key, said = line.rstrip("\n").split("|", 6)
        out[tuple(key)] = said
    return out


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def sub(a, b):
    return tuple(x - y for x, y in zip(a, b))


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def tet(a, b, c, d):
    return abs(dot(sub(b, a), cross(sub(c, a), sub(d, a)))) / 6


def behind(t, m):
    """The volume of tetrahedron `t` where m.x < 0."""
    low = [p for p in t if dot(p, m) <= 0]
    high = [p for p in t if dot(p, m) > 0]
    if not high:
        return tet(*t)
    if not low:
        return 0.0

    def cut(p, q):
        a, b = dot(p, m), dot(q, m)
        return tuple(x + (y - x) * a / (a - b) for x, y in zip(p, q))

    if len(low) == 1:
        return tet(low[0], *(cut(low[0], h) for h in high))
    if len(high) == 1:
        return tet(*t) - tet(high[0], *(cut(high[0], l) for l in low))
    (a, b), (c, d) = low, high
    ac, ad, bc, bd = cut(a, c), cut(a, d), cut(b, c), cut(b, d)
    return tet(a, b, bc, bd) + tet(a, ac, bc, bd) + tet(a, ac, ad, bd)


def solid(family, s, length):
    """Tetrahedra of a convex body: a prism of two convex rings, fanned."""
    if family == "prism":
        ring = [(-length, 0), (0, 0), (0.7, 1), (-0.7, 1)]
        low, high = ([(x, y, z) for x, y in ring] for z in (0, 1))
    elif family == "roof":
        low = [(-length - 1, -1, -s), (-length - 1, 1, -s), (-length, 0, 0)]
        high = [(1, -1, -s), (1, 1, -s), (0, 0, 0)]
    else:  # "cut": the roof's end, from x = -length on
        low = [(-length, -1, -s), (-length, 1, -s), (-length, 0, 0)]
        high = [(1, -1, -s), (1, 1, -s), (0, 0, 0)]
    n = len(low)
    sides = [(low[i], low[(i + 1) % n], high[(i + 1) % n], high[i]) for i in range(n)]
    faces = [low, high] + sides
    middle = tuple(sum(p[i] for p in low + high) / (2 * n) for i in range(3))
    return [(middle, f[0], f[i], f[i + 1]) for f in faces for i in range(1, len(f) - 1)]


def wanted(key, eps):
    family, s, k, _, plane, op = key
    body, m = solid(family, float(s), float(k) * eps), PLANES[int(plane)]
    whole, low = sum(tet(*t) for t in body), sum(behind(t, m) for t in body)
    return {"split": (low, whole - low), "inter": (low,), "minus": (whole - low,),
            "union": (108 + whole - low,)}[op]


def built(said):
    return said is not None and not said.startswith(("REFUSED", "PANIC", "NOBODY"))


def read(said):
    words = said.replace("Some(", "").replace(")", "").replace("None", "0").replace("empty", "0")
    return [float(w) for w in words.split()]


def main():
    head, base = map(load, sys.argv[1:3])
    eps = float(sys.argv[1].rsplit("/", 1)[-1].removesuffix(".txt").split("-", 1)[1])
    cuts = [k for k in set(head) | set(base) if k[4] != "body"]
    for title, kinds in (("straight, hook", FIRST), ("steep", ("steep+y", "steep-y", "steep+z", "steep-z")),
                         ("line", ("line",))):
        some = sorted(k for k in cuts if k[3] in kinds)
        count, lost, gained = collections.Counter(), collections.Counter(), collections.Counter()
        for k in some:
            h, b = built(head.get(k)), built(base.get(k))
            count["head"] += h
            count["base"] += b
            if h != b:
                (gained if h else lost)[k[0], k[1], float(k[2]), k[3], (head if b else base).get(k, "no body")[:60]] += 1
            for name, run, there in (("head", head, h), ("base", base, b)):
                if there:
                    off = max(abs(x - y) for x, y in itertools.zip_longest(read(run[k]), wanted(k, eps), fillvalue=math.inf))
                    count[name + " worst"] = max(count[name + " worst"], off)
                    if off > 2e-8 + 10 * eps:
                        count[name + " wrong"] += 1
                        print("WRONG", name, k, run[k], wanted(k, eps))
        print(f"{title}: cuts read {len(some)}; built: head {count['head']}, base {count['base']}; "
              f"wrong volume: head {count['head wrong']}, base {count['base wrong']} "
              f"(worst off {count['head worst']:.1e}, {count['base worst']:.1e})")
        for what, moves in (("lost", lost), ("gained", gained)):
            print(f"  {what} {sum(moves.values())}")
            for k, n in sorted(moves.items()):
                print("   ", *k, n)


main()
