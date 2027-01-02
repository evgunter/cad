"""Review probe: faces of two sections, the one exactly on its spheroid and the other off it by part of the band.
What moves: the first edge alone (its end, its start, the whole turned about the axis), a vertex's stored point
alone, and the first section's plane with its corners kept on both. corner.py SEED COUNT [kappa lo hi [slide|off|round]] > file
slide: both sections are exact, and the second is turned about the axis by 5e-10 so that only the corners part."""
import sys, runpy, random
from mpmath import mpf, mp
args = sys.argv[1:]; sys.argv = ['gen', '1', '0', 'off']
g = runpy.run_path(__file__.replace('corner', 'gen')); R = random.Random(int(args[0])); mp.dps = 40
add, sub, mul, dot, cross, unit, rdir, basis, hx = (g[k] for k in 'add sub mul dot cross unit rdir basis hx'.split()); sqrt, cos, sin = mp.sqrt, mp.cos, mp.sin
lo, hi = (float(args[2]), float(args[3])) if len(args) > 2 else (-.7, .7)
def pair(n1, d1, n2, d2, v):
    c = dot(n1, n2); q = 1 - c * c
    f = add(mul(n1, (d1 - d2 * c) / q), mul(n2, (d2 - d1 * c) / q)); m = cross(n1, n2); s = sqrt((1 - dot(f, f)) / q)
    P, Q = add(f, mul(m, s)), sub(f, mul(m, s)); return [[(n1, d1, Q, P, False, True), (n2, d2, P, Q, False, True)]]
how = args[4] if len(args) > 4 else 'off'
for case in range(int(args[1])):
    kap = mpf(float(10 ** R.uniform(lo, hi))); a = mpf(1); C = [mpf(0)] * 3; u, v = basis(k := rdir()); K = [u, v, k]
    gd = rdir(); u1, v1 = basis(gd); h = mpf(R.uniform(.3, 1.2)); n1 = add(mul(u1, cos(h)), mul(gd, sin(h))); n2 = add(mul(u1, -cos(h)), mul(gd, sin(h)))
    d1, d2 = mpf(R.uniform(-.2, .2)), mpf(R.uniform(-.2, .2)); e = mpf(5e-10)
    sh = mul(rdir(), e); shift = [[[mpf(0)] * 8, sh + [mpf(0)] * 5]]
    if how != 'off': shift = [[[mpf(0)] * 8] * 2]
    def slid(x):
        if how == 'off': return x
        x = list(x)
        for p in (24, 27, 30):
            w = cross(k, x[p:p + 3]); w2 = cross(k, w)
            for j in range(3): x[p + j] += e * w[j]
        return x
    shape, x = g['numbers'](kap, a, C, K, pair(n1, d1, n2, d2, v1), shift); x = slid(x)
    eps = mpf(10) ** -12
    U = [slid(g['numbers'](kap, a, C, K, pair(n1, d1 + q, n2, d2, v1), shift)[1]) for q in (eps, -eps)]
    def put(x, V): return x[:24] + V[0] + x[24:] + V[1]
    def start(x, i):
        e = x[11 + 13 * i:24 + 13 * i]; w = unit(e[3:6]); uu = unit(e[6:9]); vv = cross(w, uu)
        return add(add(e[0:3], mul(uu, e[9] * cos(e[11]))), mul(vv, e[10] * sin(e[11])))
    # vertex 0 is edge 0's start, vertex 1 its end, as the first section has them
    def ends(x):
        e = x[11:24]; y = x[:22] + [x[23]] + x[23:]; return [start(x, 0), start(y, 0)]
    V = ends(x); n = len(x); z = [[mpf(0)] * 3] * 2
    one = lambda i: [mpf(1) if j == i else mpf(0) for j in range(n)]
    turn = [mpf(0)] * n
    for p in (11, 14, 17):
        for j in range(3): turn[p + j] = cross(k, x[p:p + 3])[j]
    seeds = [put(one(22), z), put(one(23), z), put(turn, z), put([mpf(0)] * n, [rdir(), z[1]]), put([mpf(0)] * n, [z[0], rdir()])]
    both = [[(p - q) / (2 * eps) for p, q in zip(*w)] for w in [U] + [list(t) for t in []]]
    dV = [[(p - q) / (2 * eps) for p, q in zip(a1, b1)] for a1, b1 in zip(ends(U[0]), ends(U[1]))]
    seeds.append(put(both[0], dV))
    U = [slid(g['numbers'](kap * (1 + q), a, C, K, pair(n1, d1, n2, d2, v1), shift)[1]) for q in (eps, -eps)]
    seeds.append(put([(p - q) / (2 * eps) for p, q in zip(*U)], [[(p - q) / (2 * eps) for p, q in zip(a1, b1)] for a1, b1 in zip(ends(U[0]), ends(U[1]))]))
    U = [slid(g['numbers'](kap, a, C, K, pair(n1, d1, n2, d2 + q, v1), shift)[1]) for q in (eps, -eps)]
    seeds.append(put([(p - q) / (2 * eps) for p, q in zip(*U)], [[(p - q) / (2 * eps) for p, q in zip(a1, b1)] for a1, b1 in zip(ends(U[0]), ends(U[1]))]))
    print('case', f'c{args[0]}-{case}-lune-{mp.nstr(kap, 3)}', '1', '2', 'E+,E+'); xx = put(x, V)
    print('x', *map(hx, xx)); print('w', *[hx(0)] * len(xx))
    for s in seeds: print('s', *map(hx, s))
