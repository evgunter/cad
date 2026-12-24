"""MAJOR 1 against 50-digit arithmetic: the dump of `probe_lowest_dense`."""
import sys
from decimal import Decimal as D, getcontext
getcontext().prec = 50
def sincos(x):
    s, c, term, n = D(0), D(0), D(1), 0
    while abs(term) > D(10) ** -60:
        if n % 2 == 0: c += term if (n // 2) % 2 == 0 else -term
        else: s += term if (n // 2) % 2 == 0 else -term
        n += 1; term = term * x / n
    return s, c
def cross(a, b): return (a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0])
def dot(a, b): return sum(x*y for x, y in zip(a, b))
def norm(a): return dot(a, a).sqrt()
eps = D(sys.argv[2]); rows = 0; confirmed = 0; worst = (D(0), None)
for ln in open(sys.argv[1]):
    f = ln.split(); v = [D(float(x)) for x in f[:16]]
    ap, n, a, o, d, root, end, slant = v[0:3], v[3:6], v[6], v[7:10], v[10:13], v[13], v[14], v[15]
    nn, dn = norm(n), norm(d); n = [x/nn for x in n]; d = [x/dn for x in d]
    sn, cs = sincos(a)
    def E(t):
        p = [o[i] + d[i]*t - ap[i] for i in range(3)]
        return norm(cross(p, n))*cs - abs(dot(p, n))*sn
    lo, hi = root, end
    for _ in range(200):
        p, q = lo + (hi-lo)/3, hi - (hi-lo)/3
        if E(p) < E(q): hi = q
        else: lo = p
    dip = E((lo+hi)/2); rows += 1
    ok = abs(E(root)) <= eps and abs(E(end)) <= eps and dip < -eps
    confirmed += ok
    if -dip > worst[0]: worst = (-dip, (float(a), float(slant), float(E(root)/eps), float(E(end)/eps), f[16]))
print(f"{rows} runs read On; {confirmed} have the root and the end within the zero and a point past it, exactly")
print(f"deepest dip read On: {float(worst[0]/eps):.3f} eps  (half angle, slant, root/eps, end/eps, between Stays) = {worst[1]}")
