#!/usr/bin/env python3
"""How much the rule's remainder can miss where the panel's node reads G
exactly (|s| <= 0.875 there) and the panel-wide jet reads the truncated
series (|s| > 0.875 somewhere on it).  The expansion summed is G*q's to
order 15 at the node; the remainder taken is the 16th coefficient of
G_t*q, G_t the truncated G.  What is missing is c16((G - G_t) q) * moment.
Compare with the pad that the code adds for the truncation (left*|q|*len)
and with the settled remainder (1e-14 * size * len)."""
from mpmath import mp, mpf, sqrt, atanh, atan, cos, sin, taylor, fabs
mp.dps = 80
TERMS = 13
def tail(x):
    r = sqrt(fabs(x))
    xb = (atanh(r)/r - 1) if x > 0 else (atan(r)/r - 1)
    return xb - sum(x**(n+1)/(2*n+3) for n in range(TERMS))
def delta(k, s):
    w = sqrt(k*k + (1-k*k)*s*s)
    x = (1-k*k)*(1-s)**2/(1+w)**2
    return k*k*tail(x)/((1+w)*(1+s)), x, w
for k, tilt, d in ((100, 0.3, 0.95), (0.01, 0.3, 0.95), (10, 0.3, 0.95), (100, 1.2, 0.2), (0.01, 1.2, 0.2)):
    k = mpf(k)
    ct, st = cos(mpf(tilt)), sin(mpf(tilt))
    r = sqrt(1 - mpf(d)**2)
    at, amp = d*ct, r*st
    s_of = lambda t: at - amp*cos(t)
    q_of = lambda t: r*r*ct + d*r*st*cos(t)
    c = (at - mpf('0.875'))/amp
    if abs(c) >= 1:
        print(k, tilt, d, "never crosses 0.875"); continue
    from mpmath import acos
    t0 = acos(c)
    for h in (mpf('0.01'), mpf('0.03'), mpf('0.1')):
        worst = 0
        for j in range(-4, 5):
            t = t0 + h*j/4
            if fabs(s_of(t)) >= 1: continue
            c16 = taylor(lambda u: delta(k, s_of(u))[0]*q_of(u), t, 16)[16]
            worst = max(worst, fabs(c16))
        miss = worst*2*h**17/17
        dl, x, w = delta(k, s_of(t0 + h))
        left = fabs(x)**(TERMS+1)/((2*TERMS+3)*(1-fabs(x)))*k*k/(1+w)/(1+s_of(t0+h))
        pad = left*fabs(q_of(t0))*2*h
        settle = mpf('1e-14')*max(k, 1)*2*h
        print(f"k={float(k)} ({tilt},{d}) h={float(h)}: missing remainder {float(miss):.2e}, the truncation's pad {float(pad):.2e}, settled remainder {float(settle):.2e}, x there {float(x):.3f}")
