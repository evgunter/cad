"""Round 3: the repeated turn with the direction stored as made and made unit at the read; run: python3 -I probe7.py"""



import math, random
from fractions import Fraction as F

U = 2.0 ** -53
rnd = random.Random(20261223)

def dot(a, b): return a[0]*b[0] + a[1]*b[1] + a[2]*b[2]
def norm(v): return math.sqrt(dot(v, v))
def normalize(v):
    n = norm(v); return (v[0]/n, v[1]/n, v[2]/n)
def step(v):
    k = 1.0 - 0.5 * (dot(v, v) - 1.0); return (v[0]*k, v[1]*k, v[2]*k)
def mat_vec(m, v): return tuple(dot(r, v) for r in m)
def rand_unit():
    while True:
        v = (rnd.gauss(0, 1), rnd.gauss(0, 1), rnd.gauss(0, 1))
        if norm(v) > 1e-3: return normalize(v)
def rotation(axis, ang):
    x, y, z = axis; c, s = math.cos(ang), math.sin(ang); t = 1 - c
    return ((t*x*x + c, t*x*y - s*z, t*x*z + s*y),
            (t*x*y + s*z, t*y*y + c, t*y*z - s*x),
            (t*x*z - s*y, t*y*z + s*x, t*z*z + c))
def exact_defect(v):  # v.v - 1 exactly, in units of u
    e = sum(F(c) * F(c) for c in v) - 1
    return float(e) / U
def today(v):  # (stored, stretch) under measured(): keep within charge, else square
    n = dot(v, v)
    if abs(n - 1.0) <= 16 * U * (abs(n) + 1.0): return v, 1.0
    l = norm(v); return (v[0]/l, v[1]/l, v[2]/l), l


def stats(a): a = sorted(a); return 'median %.2f  p99 %.2f  max %.2f' % (a[len(a)//2], a[int(len(a)*.99)], a[-1])



print("== 5. one turn repeated 100 times: a 1,000 m line's end against its vertex,")
print("   along the line, in units of 1.1e-13 m (median / worst over 400 lines);")
print("   'circle' is a 500 m radius against a moved point of it")
def polar_step(m):
    g = [[sum(m[k][i]*m[k][j] for k in range(3)) - (1.0 if i == j else 0.0) for j in range(3)] for i in range(3)]
    return tuple(tuple(m[i][j] - 0.5*sum(m[i][k]*g[k][j] for k in range(3)) for j in range(3)) for i in range(3))
for label, fix in (("motion as stored", lambda m: m), ("motion stepped once at its mint", polar_step)):
    out = {"today (t stretched)": [], "normalize, t kept": [], "as made, unit at the read": [], "circle": []}; lens = []
    for _ in range(400):
        m = fix(rotation(rand_unit(), rnd.uniform(0, 2*math.pi)))
        d0 = rand_unit(); o = tuple(rnd.uniform(-1, 1) for _ in range(3)); t0 = 1000.0
        vtx = tuple(o[i] + t0 * d0[i] for i in range(3)); c = o; r = rand_unit(); pc = tuple(c[i] + 500.0*r[i] for i in range(3))
        dt, tt, dn = d0, t0, d0; k3 = rnd.choice([1.0, 3.0, 0.1, 250.0]); dr = tuple(k3 * x for x in d0)
        for i in range(100):
            vtx = mat_vec(m, vtx); o = mat_vec(m, o); pc = mat_vec(m, pc)
            dt, k = today(mat_vec(m, dt)); tt *= k
            dn = normalize(mat_vec(m, dn)); dr = mat_vec(m, dr)
        c = o
        lens.append(abs(norm(dr) / k3 - 1.0) / U)
        for name, (dd, t) in (("today (t stretched)", (dt, tt)), ("normalize, t kept", (dn, t0)), ("as made, unit at the read", (normalize(dr), t0))):
            e = tuple(vtx[i] - (o[i] + t * dd[i]) for i in range(3))
            out[name].append(abs(dot(e, dn)) / 1.1e-13)
        out["circle"].append(abs(norm(tuple(pc[i] - c[i] for i in range(3))) - 500.0) / 1.1e-13)
    for name, a in out.items():
        a = sorted(a); print(" %-32s %-22s %.1f / %.1f" % (label, name, a[len(a)//2], a[-1]))

    print("   stored length drift of the as-made vector after 100 turns: worst %.0f u (read by nothing)" % max(lens))
