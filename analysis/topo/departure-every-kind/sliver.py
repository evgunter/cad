"""The block and the pointed solid of rv_sweep's pose pointed|wall|block|3.14|TILT|ROLL,
their common volume without the kernel: along the block's third axis the cone's
inequality is a quadratic, so its chord is exact; the two other axes by Gauss panels."""
import math, sys
from math import sqrt, sin, cos, pi
mpf = float
tilt, roll = mpf(sys.argv[1]), mpf(sys.argv[2])
def gauss(n):
    r = []
    for i in range(n):
        x = cos(pi * (i + 0.75) / (n + 0.5))
        for _ in range(60):
            a, b = 1.0, x
            for k in range(2, n + 1): a, b = b, ((2*k-1)*x*b - (k-1)*a) / k
            d = n * (x * b - a) / (x * x - 1); x -= b / d
        r.append((x, 2 / ((1 - x * x) * d * d)))
    return r
G = gauss(24)
quad = lambda h, r: sum(w * h((r[0]+r[1])/2 + x*(r[1]-r[0])/2) for x, w in G) * (r[1]-r[0])/2
A = lambda a, b: [x + y for x, y in zip(a, b)]
M = lambda a, s: [x * s for x in a]
D = lambda a, b: sum(x * y for x, y in zip(a, b))
X = lambda a, b: [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
N = lambda a: M(a, 1 / sqrt(D(a, a)))
t = mpf('0.7'); out = [cos(t), mpf(0), sin(t)]; up = [mpf(0), mpf(1), mpf(0)]
y0 = mpf('1.7'); p = A(M(out, 1 - y0 / 2), M(up, y0))
ruling = N(A(up, M(out, -mpf(1) / 2))); normal = N(A(out, M(up, mpf(1) / 2)))
e = N(A(M(ruling, -1), M(normal, tilt)))
side = N(X(e, normal)); upp = X(side, e)
f = A(M(side, cos(roll)), M(upp, sin(roll))); g = X(e, f)
L = (mpf('0.31'), mpf('0.23'), mpf('0.27'))
Q = lambda a, b: a[0]*b[0] + a[2]*b[2] - a[1]*b[1] / 4   # x^2+z^2-(y-2)^2/4
apex = [mpf(0), mpf(2), mpf(0)]
def chord(u, v):
    q = A(A(A(p, M(apex, -1)), M(e, u)), M(f, v))
    a, b, c = Q(g, g), Q(q, g), Q(q, q)
    d = b * b - a * c
    if d <= 0: return mpf(0)
    r = sqrt(d); lo, hi = sorted([(-b - r) / a, (-b + r) / a])
    if a < 0: raise SystemExit('the chord is outside two roots')
    return max(mpf(0), min(hi, L[2]) - max(lo, mpf(0)))
def area(u):
    if chord(u, mpf(0)) == 0 and chord(u, mpf('1e-9')) == 0: return mpf(0)
    lo, hi = mpf(0), L[1]
    if chord(u, hi) > 0: top = hi
    else:
        for _ in range(90):
            m = (lo + hi) / 2
            if chord(u, m) > 0: lo = m
            else: hi = m
        top = lo
    return quad(lambda s: chord(u, top * (1 - s * s)) * 2 * s * top, [0, 1])
PANELS = int(sys.argv[3]) if len(sys.argv) > 3 else 40
v = sum(quad(area, [L[0]*i/PANELS, L[0]*(i+1)/PANELS]) for i in range(PANELS))
H, T = 2 * pi / 3, L[0] * L[1] * L[2]
inside = [D(A(apex, M(p, -1)), w) for w in (e, f, g)]
print('common %s' % '%.8g' % v); print('h+t %s  h-t %s  t-h %s' % tuple('%.12g' % x for x in (H+T-v, H-v, T-v)))
print('apex in the block frame', ['%.6g' % x for x in inside])
