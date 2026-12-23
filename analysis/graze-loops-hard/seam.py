"""`seam`: a tube closed in u through the cylinder's wall, 0.3 under the end. S(u, v) =
(x0 + 0.4 v, r cos 2 pi u, -0.3 + r sin 2 pi u), r = 0.05, the circle interpolated by a quintic
spline on 16 spans (closed exactly in position at u = 0 = 1). The section is one closed curve round
the tube, inside both faces; in the chart it runs from the side u = 0 to the side u = 1, which is
the tube's seam and bounds nothing. The twin stops 0.1 short of the cylinder. Writes cases.seam.txt."""
from hardfix import *
from mpmath import pi
def seam(x0):
    UB = [mpf(k)/16 for k in range(1, 16)]
    K5 = clamped(UB, 5); g5, Mi = collocation(K5, 5)
    r = F('.05')
    yc = Mi*matrix([r*cos(2*pi*t) for t in g5]); zc = Mi*matrix([-F('.3') + r*sin(2*pi*t) for t in g5])
    KV = clamped([], 3)
    P, W = [], []
    for i in range(len(g5)):
        for j in range(4):
            P.append([float(x0 + F('.4')*mpf(j)/3), float(yc[i]), float(zc[i])]); W.append(1.0)
    return [float(k) for k in K5], [float(k) for k in KV], P, W
with open('cases.seam.txt', 'w') as out, open('truth.seam.txt', 'w') as truth:
    for es in EPS:
        for kind, x0 in (('loop', F('.8')), ('twin', F('.5'))):
            nt = seam(x0); S = surf(nt)
            # the truth: phi = x^2 + y^2 - 1 along v at 64 values of u, and the seam's closure
            cross = []
            for k in range(64):
                u = mpf(k)/64; f = lambda v: (lambda p: p[0]**2 + p[1]**2 - 1)(S(u, v))
                if f(0)*f(1) < 0:
                    a, b = mpf(0), mpf(1)
                    for _ in range(80):
                        m = (a+b)/2
                        if f(a)*f(m) <= 0: b = m
                        else: a = m
                    cross.append((u, a, S(u, a)[2]))
            gap = max(abs(a-b) for a, b in zip(S(0, F('.5')), S(1, F('.5'))))
            name = f"seam|{es}|{kind}"
            line = f"{name}\tcrossings={len(cross)} of 64" + (f" v in [{mp.nstr(min(c[1] for c in cross), 6)}, {mp.nstr(max(c[1] for c in cross), 6)}] z in [{mp.nstr(min(c[2] for c in cross), 5)}, {mp.nstr(max(c[2] for c in cross), 5)}]" if cross else "") + f" seam_gap={mp.nstr(gap, 3)}"
            print(line); truth.write(line+'\n')
            assert (len(cross) == 64) is (kind == 'loop') and len(cross) in (0, 64)
            KU, KV, P, W = nt
            out.write('\t'.join([name, es, ' '.join(map(repr, KU)), ' '.join(map(repr, KV)), ' '.join(repr(x) for p in P for x in p), ' '.join(map(repr, W)), 'cyl', '-1 0'])+'\n')
