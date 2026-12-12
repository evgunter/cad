import math, random
from mpmath import mp, mpf
mp.dps = 60
def f64_meter(c, R, C, a, rho, p):
    w = [p[i]-c[i] for i in range(3)]
    h = sum((C[i]-c[i])*a[i] for i in range(3))
    cr = [a[1]*w[2]-a[2]*w[1], a[2]*w[0]-a[0]*w[2], a[0]*w[1]-a[1]*w[0]]
    s = math.sqrt(cr[0]*cr[0]+cr[1]*cr[1]+cr[2]*cr[2])
    cs = a[0]*w[0]+a[1]*w[1]+a[2]*w[2]
    fa = lambda sine, cosine: math.pi*0.5 + math.atan2(0.0 - cosine, sine)
    return (fa(rho, h) - fa(s, cs)) * R
def mp_meter(c, R, C, a, rho, p):
    c, C, a, p = [[mpf(x) for x in v] for v in (c, C, a, p)]; R = mpf(R); rho = mpf(rho)
    w = [p[i]-c[i] for i in range(3)]
    h = sum((C[i]-c[i])*a[i] for i in range(3))
    cr = [a[1]*w[2]-a[2]*w[1], a[2]*w[0]-a[0]*w[2], a[0]*w[1]-a[1]*w[0]]
    s = mp.sqrt(sum(x*x for x in cr)); cs = sum(a[i]*w[i] for i in range(3))
    return (mp.atan2(rho, h) - mp.atan2(s, cs)) * R
def mp_height(c, R, C, a, rho, p):
    C, a, p = [[mpf(x) for x in v] for v in (C, a, p)]
    return sum(a[i]*(p[i]-C[i]) for i in range(3))
random.seed(7)
worst = {}
signflip = 0; n = 0
for R in (1e-3, 1.0, 1e3):
    for far in (False, True):
        c = [300.0, -700.0, 450.0] if far else [0.0, 0.0, 0.0]
        if far and R > 100: c = [100.0, -200.0, 50.0]
        mx = 0; mxcase = None
        for _ in range(40000):
            beta = random.choice([10**random.uniform(-7, 0), random.uniform(0, math.pi), math.pi - 10**random.uniform(-7, 0), math.pi/2 + random.uniform(-1e-9, 1e-9)])
            # pole at north; axis tilted by phi = beta - d/R
            d = random.choice([0.0, 1, -1]) * 10**random.uniform(-14, -6) * random.choice([1, R])
            mode = random.random()
            if mode < 0.1: phi = 0.0          # axis through the pole
            elif mode < 0.15: phi = math.pi   # antipodal axis
            else: phi = beta - d/R
            az = random.uniform(0, 2*math.pi)
            a = [math.sin(phi)*math.cos(az), math.sin(phi)*math.sin(az), math.cos(phi)]
            p = [c[0], c[1], c[2] + R]
            C = [c[i] + a[i]*math.cos(beta)*R for i in range(3)]
            rho = math.sin(beta)*R
            got = f64_meter(c, R, C, a, rho, p); true = mp_meter(c, R, C, a, rho, p)
            err = abs(mpf(got) - true)
            n += 1
            if err > mx: mx, mxcase = err, (beta, phi, float(true), got)
            ht = mp_height(c, R, C, a, rho, p)
            if ht * true < 0 and abs(true) > 1e-13 * max(R,1): signflip += 1
        print('R=%g far=%s: worst |f64 - exact| = %.3g m  (%.2f ulp(R), %.3g of eps_min=2e-13) at beta=%.6g phi=%.6g true=%.3g' % (R, far, float(mx), float(mx)/(R*1.1e-16), float(mx)/2e-13, mxcase[0], mxcase[1], mxcase[2]))
print('cases', n, 'height-vs-distance sign disagreements beyond 1e-13:', signflip)
# degenerate inputs
print('pole on axis (sine=+0):', f64_meter([0,0,0],1.0,[0,0,math.cos(0.3)],[0,0,1.0],math.sin(0.3),[0,0,1.0]), 'expect 0.3')
print('pole antipodal:', f64_meter([0,0,0],1.0,[0,0,math.cos(0.3)],[0,0,1.0],math.sin(0.3),[0,0,-1.0]), 'expect', 0.3-math.pi)
print('--- sign of height vs sign of distance, stored data exact (60 digits)')
random.seed(11)
for R, c in ((1.0, [0.0,0.0,0.0]), (1.0, [300.0,-700.0,450.0]), (1e-2, [0.3,0.2,-0.1]), (1e3, [0.0,0.0,0.0])):
    worst = (0, None); cnt = 0; tot = 0
    for _ in range(60000):
        beta = 10**random.uniform(-7, 0)
        d = random.choice([1, -1]) * 10**random.uniform(-15, -8) * R
        phi = beta - d/R
        if phi <= 0: continue
        az = random.uniform(0, 2*math.pi)
        a = [math.sin(phi)*math.cos(az), math.sin(phi)*math.sin(az), math.cos(phi)]
        p = [c[0], c[1], c[2] + R]
        C = [c[i] + a[i]*math.cos(beta)*R for i in range(3)]
        rho = math.sin(beta)*R
        true = mp_meter(c, R, C, a, rho, p); ht = mp_height(c, R, C, a, rho, p)
        tot += 1
        if ht * true < 0:
            cnt += 1
            if abs(true) > worst[0]: worst = (abs(true), (beta, float(true), float(ht)))
    print('R=%g c=%s: %d of %d disagree; largest distance with the height on the other side: %.3g m at beta=%.3g (height %.3g)' % (R, c, cnt, tot, float(worst[0]), worst[1][0], worst[1][2]))
