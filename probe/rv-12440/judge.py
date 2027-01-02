"""Judge rv12440_solids' records against the geometry held, in 60-digit arithmetic.

judge.py [-v] file...   -v prints each wrong and unread record.
"""
import sys, json, math
from collections import Counter, defaultdict
import mpmath as mp
mp.mp.dps = 60
import numpy as np
X, W = np.polynomial.legendre.leggauss(40)
XT, WT = np.polynomial.legendre.leggauss(12)

def dot(a, b): return sum(x * y for x, y in zip(a, b))
def sub(a, b): return [x - y for x, y in zip(a, b)]
def M(v): return [mp.mpf(x) for x in v]

def held(p):
    """The corner edge nearest the axis against the held cone: depth, radius, crossings, half run."""
    o, a, k = M(p["apex"]), M(p["axis"]), mp.mpf(p["tan"])
    n = mp.sqrt(dot(a, a)); a = [x / n for x in a]
    def rho(q):
        w = sub(q, o); h = dot(w, a)
        return mp.sqrt(dot(w, w) - h * h), h
    bar = [M(v) for v in p["bar"]]
    near = sorted(bar, key=lambda q: rho(q)[0] - k * abs(rho(q)[1]))[:2]
    q, e = near
    d = sub(e, q); L = mp.sqrt(dot(d, d)); d = [x / L for x in d]
    assert abs(L - mp.mpf("0.6")) < 1e-9, L
    w = sub(q, o); h0, hd = dot(w, a), dot(d, a)
    A = 1 - hd * hd * (1 + k * k)
    B = dot(w, d) - h0 * hd * (1 + k * k)
    C = dot(w, w) - h0 * h0 * (1 + k * k)
    at = lambda t: [x + y * t for x, y in zip(q, d)]
    t = -B / A
    t = min(max(t, 0), L)
    r, h = rho(at(t))
    h = abs(h); depth = k * h - r
    disc = B * B - A * C
    cross = []
    if disc > 0:
        s = mp.sqrt(disc)
        cross = [[float(x) for x in at(u)] for u in ((-B - s) / A, (-B + s) / A) if 0 < u < L]
    return float(depth), float(k * h), cross

def volume(d, R, s, lean, L=0.3):
    """The bar's corner within the frustum: corner edge d within radius R, taper s, integrated over the edge."""
    x0 = R - d
    zm = min(math.sqrt(d * (2 * R - d)), L)
    full = zm < L
    tot = 0.0
    for x, w in zip(X, W):
        if full: z, dz = zm * math.sin(math.pi / 2 * x), zm * math.pi / 2 * math.cos(math.pi / 2 * x)
        else: z, dz = zm * x, zm
        g = lambda t, k: (d * (2 * R - d) - z * z - 2 * (R * s + x0 * k) * t + (s * s - k * k) * t * t) / (math.sqrt((R - s * t) ** 2 - z * z) + x0 + k * t)
        for k, sg in ((math.tan(lean), 1), (1 / math.tan(lean), -1)):
            ss = s * sg
            f = lambda t: (d * (2 * R - d) - z * z - 2 * (R * ss + x0 * k) * t + (ss * ss - k * k) * t * t) / (math.sqrt((R - ss * t) ** 2 - z * z) + x0 + k * t)
            a2, b2, c2 = k * k - ss * ss, 2 * (R * ss + x0 * k), d * (2 * R - d) - z * z
            if c2 <= 0: continue
            T = 2 * c2 / (b2 + math.sqrt(b2 * b2 + 4 * a2 * c2))
            tot += w * dz * sum(wt * T / 2 * f(T / 2 * (xt + 1)) for xt, wt in zip(XT, WT))
    return tot

def has(points, want, tol):
    return any(math.dist(p, want) <= tol for p in points)

def judge(r, p, h):
    eps = r["eps"]; depth, R, cross = h
    kind = r["is"]
    if kind in ("refused", "panic"): return "refused", (r["why"] if kind == "refused" else "panic: " + r["why"][:50])
    sunk = r["sunk"]; op, order = r["op"].split()
    V = volume(depth, R, r["slope"], r["lean"]) if sunk else 0.0
    A, B = p["sv"]["vol"], p["bv"]["vol"]
    fa, fb = (p["sf"], 6) if order == "sb" else (6, p["sf"])
    first = A if order == "sb" else B
    if not sunk:
        if op == "meet": return ("right", "") if kind == "empty" else ("WRONG", "a body from two apart")
        if kind == "empty": return "WRONG", "empty"
        want = (2, A + B, fa + fb) if op == "join" else (1, first, fa)
        if (r["solids"], r["faces"]) != (want[0], want[2]): return "WRONG", f"{r['solids']} solids {r['faces']} faces of two apart"
        if "novol" in r: return "unread", r["novol"][:60]
        if abs(r["vol"] - want[1]) > r["pad"] + 2 * eps * r["area"] * 1e-3 + 1e-12 * first: return "WRONG", f"volume {r['vol']} want {want[1]}"
        return "right", ""
    if kind == "empty": return "WRONG", "empty"
    if r["solids"] != 1: return "WRONG", f"{r['solids']} solids"
    if op != "meet" and r["faces"] == fa and op == "less": return "WRONG", "the first operand whole"
    zm = math.sqrt(depth * (2 * R - depth))
    for c in cross:
        if not has(r["at"], c, 10 * eps * (1 + R / zm)): return "WRONG", "no vertex at a crossing"
    usual = {"meet": 3, "join": fa + fb, "less": fa + 2 if order == "sb" else fa + 1}[op]
    if len(cross) == 2 and r["faces"] != usual: return "WRONG", f"{r['faces']} faces for {usual}"
    if "novol" in r: return "unread", r["novol"][:60]
    want = {"meet": V, "join": A + B - V, "less": first - V}[op]
    slack = r["pad"] + 2 * eps * (r["area"] if op == "meet" else 6 * depth * zm) + ((1e-13 * (A + B) + 1e-3 * eps * r["area"]) if op != "meet" else 0)
    # How far off as a mean move of the boundary, in eps, and of the meet's own volume.
    key = (eps, op, "x" if r["frame"] == "asis" else "turned")
    WORST[key] = max(WORST[key], abs(r["vol"] - want) / r["area"] / eps)
    if op == "meet": SHARE[key].append(abs(r["vol"] - V) / V)
    if abs(r["vol"] - want) > slack: return "WRONG", f"volume {r['vol']:.9e} want {want:.9e} slack {slack:.1e}"
    return "right", "volume told from none" if slack < V / 2 else "volume below its slack"

WORST, SHARE = defaultdict(float), defaultdict(list)

def main():
    verbose = "-v" in sys.argv
    table, why, notes, none = defaultdict(Counter), defaultdict(Counter), defaultdict(Counter), defaultdict(Counter)
    poses = defaultdict(set); bad = []
    for path in sys.argv[1:]:
        if path == "-v": continue
        pose = None
        for line in open(path):
            try: r = json.loads(line)
            except ValueError: print("cut line", path, line[:80]); continue
            cell = (r["eps"], r["frame"], "sunk" if r["sunk"] else "clear", -6 + r["half"] // 2, )
            if r["op"] == "none": none[cell][r["why"][:70]] += 1; continue
            if r["op"] == "pose":
                pose = r; h = held(r); ill = (h[0] if r["sunk"] else -h[0]) < 10 * r["eps"]
                if "vol" not in r["sv"] or "vol" not in r["bv"]: print("no operand volume", r["sv"], r["bv"])
                else:
                    b, s = r["base"], r["slope"]
                    f = math.pi / 3 * (b * b + b * (b - s) + (b - s) ** 2)
                    assert abs(r["sv"]["vol"] - f) <= r["sv"]["pad"] + 1e-9 * f, (r["sv"], f)
                poses[cell + (ill,)].add((r["k"], r["half"], r["seed"])); continue
            v, note = judge(r, pose, h)
            cell += (ill,)
            table[cell][v] += 1
            if v == "refused": why[cell][note] += 1
            elif v == "right": notes[cell][note] += 1
            else:
                why[cell][v + ": " + note.split(" ")[0]] += 1
                bad.append((abs(r["deep"]), v, note, r, h))
    print(f"{'eps':>9} {'frame':>5} {'side':>5} dec  ill  poses  right WRONG refused unread")
    for c in sorted(table):
        t = table[c]
        print(f"{c[0]:9.2e} {c[1]:>5} {c[2]:>5} 1e{c[3]} {'ill' if c[4] else '   '} {len(poses[c]):5}  {t['right']:5} {t['WRONG']:5} {t['refused']:7} {t['unread']:6}   {dict(why[c])} {dict(notes[c])}")
    for c in sorted(none): print("no pose", c, dict(none[c]))
    for k, v in sorted(WORST.items()): print('mean move at worst, eps', k, f'{v:.1e}')
    for k, v in sorted(SHARE.items()): v.sort(); print('meet volume off by, of itself', k, f'median {v[len(v)//2]:.1e} 99% {v[int(len(v)*.99)]:.1e} worst {v[-1]:.1e}')
    if verbose:
        for _, v, note, r, h in sorted(bad, key=lambda b: b[0])[:20]:
            print(v, note, {k: r[k] for k in ("eps", "frame", "half", "k", "seed", "slope", "base", "deep", "level", "lean", "about", "op", "is")}, "held depth", h[0], "radius", h[1])
main()
