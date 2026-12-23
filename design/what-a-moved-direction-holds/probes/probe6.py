"""Round 3: what is held exactly when a direction stores its vector as made. Run: python3 -I probe6.py"""
import math, random
rnd = random.Random(7)
def norm(v): return math.sqrt(sum(c*c for c in v))
def nz(v): n = norm(v); return tuple(c/n for c in v)
def cross(a, b): return (a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0])
def dot(a, b): return sum(x*y for x, y in zip(a, b))
N = 100000
par_bits = par_cross = par_raw = perp_n = perp_raw = perp_tot = dec = 0
for _ in range(N):
    v = tuple(float(rnd.randint(-9, 9)) for _ in range(3))
    if not any(v): continue
    k = float(rnd.choice([3, 5, 6, 7, 9, 10, 11, 13]))
    w = tuple(k*c for c in v)
    a, b = nz(v), nz(w)
    par_bits += a != b
    par_cross += any(cross(a, b))
    par_raw += any(cross(v, w))
    # a perpendicular integer vector
    p = cross(v, tuple(float(rnd.randint(-9, 9)) for _ in range(3)))
    if any(p):
        perp_tot += 1; perp_n += dot(a, nz(p)) != 0.0; perp_raw += dot(v, p) != 0.0
    # a decimal ratio triple as a STEP file prints it, e.g. (0.6, 0.8, 0.)
    d = tuple(round(c/10, 1) for c in v)
    dec += nz(nz(d)) != nz(d)
print("parallel pairs v, k*v with small integer entries (N=%d):" % N)
print("  stored unit: normalized bits differ in %.1f%%, their cross product is not exactly zero in %.1f%%" % (100*par_bits/N, 100*par_cross/N))
print("  stored as made: cross(v, k*v) is not exactly zero in %.1f%%" % (100*par_raw/N))
print("perpendicular integer pairs (%d): dot of the normalized pair is nonzero in %.1f%%; of the stored pair in %.1f%%" % (perp_tot, 100*perp_n/perp_tot, 100*perp_raw/perp_tot))
print("a one-decimal ratio triple read, written and read again: the stored unit moves in %.1f%%; the stored vector in 0%%" % (100*dec/N))
