"""Exact (60-digit) table of EVERY candidate of an arc x arc pair: both crossings, both centres, reach and fit on both legs."""
import sys, json, struct
from mpmath import mp, mpf, sqrt, atan2, pi, sin
mp.dps = 50
def f(x): return mpf(struct.unpack('>d', bytes.fromhex(x))[0])
def tab(line, eps, K=10):
    t = line.split(); assert t[0] == 'AA'
    O1 = (f(t[1]), f(t[2])); w1 = 1 if t[3] == '1' else -1; A1 = (f(t[4]), f(t[5])); r = f(t[6])
    O2 = (f(t[7]), f(t[8])); w2 = 1 if t[9] == '1' else -1; A2 = (f(t[10]), f(t[11]))
    sub = lambda a, b: (a[0]-b[0], a[1]-b[1]); nrm = lambda a: sqrt(a[0]**2+a[1]**2)
    R1 = nrm(sub(A1, O1)); R2 = nrm(sub(A2, O2))
    def cross2(Oa, ra, Ob, rb):
        dv = sub(Ob, Oa); d = nrm(dv); a = (d*d+ra*ra-rb*rb)/(2*d); h2 = ra*ra-a*a
        if h2 < 0: return []
        h = sqrt(h2); e = (dv[0]/d, dv[1]/d)
        return [(Oa[0]+e[0]*a-s*e[1]*h, Oa[1]+e[1]*a+s*e[0]*h) for s in (1, -1)]
    ang = lambda O, p: atan2(p[1]-O[1], p[0]-O[0])
    def red(x):
        while x < 0: x += 2*pi
        while x >= 2*pi: x -= 2*pi
        return x
    def cen(x):
        while x < -pi: x += 2*pi
        while x >= pi: x -= 2*pi
        return x
    rows = []
    for ci, C in enumerate(cross2(O1, R1, O2, R2)):
        d1 = (-(C[1]-O1[1])*w1, (C[0]-O1[0])*w1); d2 = (-(C[1]-O2[1])*w2, (C[0]-O2[0])*w2)
        turn = d1[0]*d2[1]-d1[1]*d2[0]; sg = 1 if turn > 0 else -1
        rho1 = R1-sg*w1*r; rho2 = R2-sg*w2*r
        ext1 = red((ang(O1, C)-ang(O1, A1))*w1); ext2 = red((ang(O2, A2)-ang(O2, C))*w2)
        if rho1 <= 0 or rho2 <= 0:
            rows.append(dict(corner=ci, note='rho<=0 (%.3g, %.3g eps)' % (rho1/eps, rho2/eps))); continue
        for pi_, P in enumerate(cross2(O1, rho1, O2, rho2)):
            th1 = cen((ang(O1, C)-ang(O1, P))*w1); th2 = cen((ang(O2, P)-ang(O2, C))*w2)
            m1 = min(R1, rho1)*(ext1-th1); m2 = min(R2, rho2)*(ext2-th2)
            rows.append(dict(corner=ci, cand=pi_, sigma=sg, rho=(float(rho1/eps), float(rho2/eps)), reach=(float(sin(th1)*rho1/eps), float(sin(th2)*rho2/eps)),
                             fit_head=(float(m1/eps), float(m2/eps)), fit_base=(float(R1*(ext1-th1)/eps), float(R2*(ext2-th2)/eps))))
    return rows
if __name__ == '__main__':
    st, e = sys.argv[1], sys.argv[2]
    Bd = open('%s_%s.bodies' % (st, e)).read().split('\n')
    for i in map(int, sys.argv[3:]):
        print('# body', i)
        for row in tab(Bd[i], float(e)): print('   ', {k: (tuple(round(x, 3) for x in v) if isinstance(v, tuple) else v) for k, v in row.items()})
