from mpmath import mp, mpf, sin, cos, sqrt, atan2, pi, findroot
mp.dps = 40
import sys
sys.path.insert(0, '/home/user/review-scratch/battery')
from gen import *
def lead(beta, phi, theta):
    """Pole at angle phi from the axis of a circle of angular radius beta (north pole fixed;
    circle axis tilted by phi), arc = circle less a gap of half-angle theta about the foot.
    Returns the code's `lead` = image start tangent . image chord (sign: >0 iff sweep < pi)."""
    a = V(sin(phi), 0, cos(phi)); u = V(-cos(phi), 0, sin(phi))   # param 0 at the foot (toward north)
    if phi > beta: pass
    arc = Arc(a, beta, u, theta, 2*pi - theta)
    P = Z
    img = lambda X: (lambda w: mul(sub(w, mul(P, dot(w, P))), 2/dot(sub(w, P), sub(w, P))))(X)
    X0, X1 = arc.start(), arc.end()
    t = cross(a, sub(X0, mul(a, cos(beta)))); t = unit(t)
    w = X0
    push = add(mul(sub(t, mul(P, dot(t, P))), dot(sub(w, P), sub(w, P))/2), mul(sub(w, mul(P, dot(w, P))), dot(t, P)))
    chord = sub(img(X1), img(X0))
    return dot(push, chord)
best = (9, None)
for beta in ('1e-6', '1e-3', '0.05', '0.3', '1.0', '1.5', '2.0', '3.0'):
    beta = mpf(beta)
    for x in ('0.001', '0.01', '0.1', '0.3', '0.5', '0.7', '0.9', '0.99', '0.999', '1.001', '1.01', '1.1', '1.5', '2', '5'):
        phi = beta*mpf(x)
        if phi >= pi: continue
        d = abs(beta - phi)
        # bisect theta in (0, pi): lead>0 for big gap (short arc), <0 for small gap
        lo, hi = mpf('1e-30'), pi
        if lead(beta, phi, lo) > 0: continue   # never sweeps half a turn
        for _ in range(110):
            mid = (lo+hi)/2
            if lead(beta, phi, mid) > 0: hi = mid
            else: lo = mid
        m = 2*sin(beta)*sin(lo/2)       # chord foot->end, in the code's metre (levered by rho)
        r = d/m
        if r < best[0]: best = (r, (beta, x, lo))
        print('beta %-6s phi/beta %-6s  theta* %.4f rad  d/m at half-turn boundary = %.4f' % (mp.nstr(beta,4), x, float(lo), float(r)))
print('least d/m', float(best[0]), best[1])
