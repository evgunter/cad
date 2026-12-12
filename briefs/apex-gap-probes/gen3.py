import math, random, sys
from gen import hx, norm, cross, dot, add, rdir, perp, logu
r = random.Random(11); lines = []
for i in range(12000):
    eps = r.choice([1e-6, 1e-9, 1e-12])
    axis = rdir(r); radial = perp(r, axis)
    c0 = [0.0]*3 if r.random() < 0.5 else [r.uniform(-1,1)*logu(r,1e-2,1e2) for _ in range(3)]
    rad = logu(r, 0.1, 10); lever = logu(r, 1e-1, 1e2)
    n = norm(cross(axis, perp(r, axis)))          # square to the axis to rounding
    g = eps * logu(r, 0.05, 200) * r.choice([-1,1]) if r.random() < 0.8 else 0.0
    T = 0.0 if r.random() < 0.1 else logu(r, 1.0, 1e6)
    w = axis if r.random() < 0.5 else perp(r, n)   # stated far along the axis, or anywhere along the plane
    d = (rad - g) * r.choice([-1,1])
    q = [c0[k] + n[k]*d + T*w[k] for k in range(3)]
    lines.append("c%06d cyl %s" % (i, " ".join(hx(x) for x in [eps] + q + n + c0 + axis + radial + [rad] + c0 + [lever])))
open("bodies-3.txt","w").write("\n".join(lines)+"\n")
