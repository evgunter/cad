import mpmath as mp, math, random, sys
mp.mp.dps = 50

def dist(a, c, x, y):
    a, c, x, y = map(mp.mpf, (a, c, abs(x), abs(y)))
    cands = []
    if y == 0 or x == 0:
        cands += [mp.hypot(a-x, y), mp.hypot(a+x, y), mp.hypot(x, c-y), mp.hypot(x, c+y)]
        if y == 0 and a != c:
            ct = a*x/(a*a-c*c)
            if abs(ct) <= 1:
                cands.append(mp.hypot(a*ct-x, c*mp.sqrt(1-ct*ct)))
        if x == 0 and a != c:
            st = c*y/(c*c-a*a)
            if abs(st) <= 1:
                cands.append(mp.hypot(a*mp.sqrt(1-st*st), c*st-y))
        return min(cands)
    F = lambda t: (a*x/(t+a*a))**2 + (c*y/(t+c*c))**2 - 1
    lo = -min(a, c)**2
    hi = max(a*x, c*y)*2 + 1
    while F(hi) > 0: hi *= 2
    for _ in range(400):
        mid = (lo+hi)/2
        if F(mid) > 0: lo = mid
        else: hi = mid
        if hi-lo <= abs(hi)*mp.mpf(10)**-48 + mp.mpf(10)**-60: break
    t = (lo+hi)/2
    return mp.hypot(a*a*x/(t+a*a)-x, c*c*y/(t+c*c)-y)

def off(a, c, rho, h):
    a, c, rho, h = map(mp.mpf, (a, c, rho, h))
    least, greatest = min(a, c), max(a, c)
    across, along = rho**2/a**2, (h/c)**2
    short = 1-(across+along)
    scale = mp.sqrt(across+along)
    inward = short/(1+scale)
    deep = max(inward, 0)
    slope = mp.sqrt(across/a**2+along/c**2)+deep/least
    ball = inward*least
    radius = least**2/greatest
    reach_sq = rho**2+h**2+greatest**2*max(short, 0)
    rolled = inward*(scale/slope-deep*reach_sq/(2*radius))
    outer = -inward/slope
    return max(outer, ball, rolled), (outer, ball, rolled)

def residual(a, c, rho, h):
    a, c, rho, h = map(mp.mpf, (a, c, rho, h))
    G = (rho**2/a**2+h**2/c**2-1)/2
    g = mp.sqrt(rho**2/a**4+h**2/c**4)
    F = G/g if g != 0 else -mp.inf
    return max(F, rho-a, abs(h)-c)

def inside(a, c, rho, h):
    return (mp.mpf(rho)/a)**2+(mp.mpf(h)/c)**2 < 1
