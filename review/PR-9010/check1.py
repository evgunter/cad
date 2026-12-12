import struct, sys
from mpmath import mp, mpf, sqrt, fabs
mp.dps = 80
f = lambda h: mpf(struct.unpack(">d", bytes.fromhex(h))[0])
line = [l for l in open(sys.argv[1]) if l.rstrip().endswith(sys.argv[2]) and sys.argv[3] in l][0].rstrip("\n").split("\t")
center = [f(x) for x in line[3].split()]; a = [f(x) for x in line[4].split()]
big, small = f(line[5]), f(line[6]); c = [f(x) for x in line[7].split()]; rs = f(line[8])
print("torus centre", [float(x) for x in center], "axis", [float(x) for x in a], "R", float(big), "r", float(small))
print("sphere centre", [float(x) for x in c], "rs", float(rs))
dot = lambda x, y: sum(p*q for p, q in zip(x, y))
n = sqrt(dot(a, a)); print("|axis| - 1 =", mp.nstr(n - 1, 5))
q = [x - y for x, y in zip(c, center)]
def gap(axis):
    h = dot(q, axis); perp = [x - y*h for x, y in zip(q, axis)]; rho = sqrt(dot(perp, perp))
    lv = [small + rs, fabs(small - rs)]
    ds = [sqrt((rho - big)**2 + h*h), sqrt((rho + big)**2 + h*h)]
    return min(fabs(d - l) for d in ds for l in lv), h, rho
g1, h, rho = gap([x / n for x in a]); g2, _, _ = gap(a)
print("|q| =", mp.nstr(sqrt(dot(q, q)), 8), "h =", mp.nstr(h, 8), "rho =", mp.nstr(rho, 8))
print("exact gap, axis normalised      :", mp.nstr(g1, 8))
print("exact gap, axis as stored (code's formula in exact arithmetic):", mp.nstr(g2, 8))
print("eps 2e-13, K*eps 2e-12; decisions logged:", line[9])
