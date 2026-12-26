"""Probe: a slender cone read from its apex against the same cone read from
an axis point beside the piece. Exact reference at 60 digits (mpmath).

The cone: sweep::revolve's profile (1,0),(1.0000001,1) about y, the pose of
work/oneround/a-line-against-a-cone-forms-its-quadratic-from-the-apex.md.
Half-angle about 1e-7, apex about 1e7 m from the wall.
"""
import math, random
from mpmath import mp, mpf, sin, cos, tan, atan2, sqrt
mp.dps = 60
random.seed(7)

r0, r1, h = 1.0, 1.0000001, 1.0
alpha = math.atan2(r1 - r0, h)              # stored half-angle (f64)
A = mpf(alpha)
apex_y = 0.0 - r0 / math.tan(alpha)         # the apex as today's mint derives it (f64)
print(f"half-angle {alpha:.3e}, apex at y = {apex_y:.6e}")
print(f"spacing of v (slant from apex) at the wall: {math.ulp(abs(apex_y)):.3e} m")

# The surface that each stored form STATES (exact reading of its f64 numbers).
def apex_exact(u, v):   # v slant from apex
    return (v*sin(A)*cos(u), mpf(apex_y) + v*cos(A), v*sin(A)*sin(u))
def apex_f64(u, v):
    s, c = math.sin(alpha), math.cos(alpha)
    return (v*s*math.cos(u), apex_y + v*c, v*s*math.sin(u))
def local_exact(u, v):  # axis point (0,0,0), radius r0 there, v slant from it
    rho = mpf(r0) + v*sin(A)
    return (rho*cos(u), v*cos(A), rho*sin(u))
def local_f64(u, v):
    s, c = math.sin(alpha), math.cos(alpha)
    rho = r0 + v*s
    return (rho*math.cos(u), v*c, rho*math.sin(u))
def dist(p, q): return float(sqrt(sum((mpf(a)-mpf(b))**2 for a, b in zip(p, q))))

worst_a = worst_l = 0.0
v_apex0 = r0 / math.sin(alpha)
for _ in range(2000):
    u, t = random.uniform(0, 6.28), random.uniform(0, 1)
    va = v_apex0 + t                         # a stored chart point of the wall, apex form
    worst_a = max(worst_a, dist(apex_f64(u, va), apex_exact(mpf(u), mpf(va))))
    worst_l = max(worst_l, dist(local_f64(u, t), local_exact(mpf(u), mpf(t))))
print(f"evaluation error, f64 against the stated surface: apex form {worst_a:.3e} m, local form {worst_l:.3e} m")

# The line x cone quadratic's constant term, C = (w.a)^2 - |w|^2 cos^2(alpha),
# w = p - apex, for p on the wall (true C = 0): what f64 leaves.
worst_c = worst_cl = 0.0
for _ in range(2000):
    u, t = random.uniform(0, 6.28), random.uniform(0, 1)
    p = [float(x) for x in local_exact(mpf(u), mpf(t))]
    w = (p[0], p[1] - apex_y, p[2])
    c2 = math.cos(alpha)**2
    C = w[1]*w[1] - (w[0]*w[0] + w[1]*w[1] + w[2]*w[2])*c2
    Cx = mpf(w[1])**2 - (mpf(w[0])**2 + mpf(w[1])**2 + mpf(w[2])**2)*mpf(c2)
    worst_c = max(worst_c, abs(float(mpf(C) - Cx)))
    # local form: rho_p^2 - (r0 + y*tan(alpha))^2, lengths of the piece's size
    ta = math.tan(alpha)
    rl = r0 + p[1]*ta
    Cl = (p[0]*p[0] + p[2]*p[2]) - rl*rl
    Clx = (mpf(p[0])**2 + mpf(p[2])**2) - (mpf(r0) + mpf(p[1])*mpf(ta))**2
    worst_cl = max(worst_cl, abs(float(mpf(Cl) - Clx)))
# C is a squared length; over 2r it is a distance.
print(f"line x cone constant term, f64 error as a distance (/2r): apex form {worst_c/2:.3e} m, local form {worst_cl/2:.3e} m")

# A move under the filed anchor rule: a line along x through the box, moved
# along itself by s. The rule re-anchors at the foot of the box centre, so
# every parameter shifts by s; how much one shift rounds a stored parameter.
E = 1000.0
worst = 0.0
for _ in range(20000):
    t, s = random.uniform(-E, E), random.uniform(-E, E)
    worst = max(worst, abs(float(mpf(t - s) - (mpf(t) - mpf(s)))))
print(f"one re-anchoring shift rounds a stored parameter by up to {worst:.3e} m (today's move: 0)")
# How far a rigidly carried origin can stand from the box centre after any
# moves, if it started in the box with its piece: E + D per axis at most.
print(f"a carried origin stays within {1 + 2*math.sqrt(3):.3f} box half-extents per axis")
