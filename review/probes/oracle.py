"""50-digit oracle of the reviewer's own. Area by the arcsine/log antiderivative,
flux by the chart's own vector element; both met by quadrature on a sample."""
import sys, collections
from mpmath import mp, mpf, sin, cos, pi, asin, log, sqrt, quad, diff, inf
mp.dps = 50
def lat(v): return pi/2 if v == inf else -pi/2 if v == -inf else v
def F(a, c, s):
    e2 = a*a - c*c
    if e2 == 0: return c*s
    w = sqrt(c*c + e2*s*s)
    if e2 > 0:
        e = sqrt(e2); return (s*w + c*c/e*log((e*s + w)/c))/2
    e = sqrt(-e2); return (s*w + c*c/e*asin(e*s/c))/2
def area(a, c, lo, hi, du): return a*du*(F(a, c, sin(hi)) - F(a, c, sin(lo)))
def flux(a, c, o, th, ph, lo, hi, u0, du, full):
    x = (cos(th)*cos(ph), cos(th)*sin(ph), -sin(th)); y = (-sin(ph), cos(ph), mpf(0)); k = (sin(th)*cos(ph), sin(th)*sin(ph), cos(th))
    dot = lambda p, q: sum(i*j for i, j in zip(p, q))
    cc = a*c*((hi-lo)/2 + (sin(2*hi) - sin(2*lo))/4)
    A = (mpf(0) if full else cc*(sin(u0+du)-sin(u0)), mpf(0) if full else cc*(cos(u0)-cos(u0+du)), a*a*du*(sin(hi)**2 - sin(lo)**2)/2)
    return a*a*c*du*(sin(hi)-sin(lo)) + dot(o, x)*A[0] + dot(o, y)*A[1] + dot(o, k)*A[2]
def parse(line):
    l, r = line.split('|'); t = l.split(); k = t[0]; v = [mpf(float(q)) for q in t[1:]]
    return k, v, r.split()
def truth(v):
    a, c, ox, oy, oz, th, ph, lo, hi, u0, turn = v[:11]
    full = turn < 0
    lo, hi = lat(lo), lat(hi)
    # the kernel's own width: (u0 + w) as rounded in f64, exactly
    du = 2*pi if full else mpf(float(u0) + float(turn)) - u0
    return a, c, (ox, oy, oz), th, ph, lo, hi, u0, du, full
def both(t):
    a, c, o, th, ph, lo, hi, u0, du, full = t
    return flux(a, c, o, th, ph, lo, hi, u0, du, full), area(a, c, lo, hi, du)
