"""Exact replica of the head's per-candidate pass for an arc x arc pair (both crossings, both centres): reach and the pointwise fit."""
import sys, struct
from mpmath import mp, mpf, sqrt, atan2, pi, sin
mp.dps = 40
def f(x): return mpf(struct.unpack('>d', bytes.fromhex(x))[0])
def tab(line, eps, K=10):
    t = line.split(); assert t[0] == 'AA'
    O = [(f(t[1]), f(t[2])), (f(t[7]), f(t[8]))]; w = [1 if t[3] == '1' else -1, 1 if t[9] == '1' else -1]
    A = [(f(t[4]), f(t[5])), (f(t[10]), f(t[11]))]; r = f(t[6])
    sub = lambda a, b: (a[0]-b[0], a[1]-b[1]); nrm = lambda a: sqrt(a[0]**2+a[1]**2); dot = lambda a, b: a[0]*b[0]+a[1]*b[1]; cr = lambda a, b: a[0]*b[1]-a[1]*b[0]
    R = [nrm(sub(A[k], O[k])) for k in (0, 1)]
    def cross2(Oa, ra, Ob, rb):
        dv = sub(Ob, Oa); d = nrm(dv); a = (d*d+ra*ra-rb*rb)/(2*d); h2 = ra*ra-a*a
        if h2 < 0: return []
        h = sqrt(h2); e = (dv[0]/d, dv[1]/d)
        return [(Oa[0]+e[0]*a-s*e[1]*h, Oa[1]+e[1]*a+s*e[0]*h) for s in (1, -1)]
    ang = lambda Oc, p: atan2(p[1]-Oc[1], p[0]-Oc[0])
    def red(x):
        while x < 0: x += 2*pi
        while x >= 2*pi: x -= 2*pi
        return x
    def cen(x):
        while x < -pi: x += 2*pi
        while x >= pi: x -= 2*pi
        return x
    rows = []
    for ci, C in enumerate(cross2(O[0], R[0], O[1], R[1])):
        d1 = (-(C[1]-O[0][1])*w[0], (C[0]-O[0][0])*w[0]); d2 = (-(C[1]-O[1][1])*w[1], (C[0]-O[1][0])*w[1])
        sg = 1 if cr(d1, d2) > 0 else -1
        rho = [R[k]-sg*w[k]*r for k in (0, 1)]
        if rho[0] <= 0 or rho[1] <= 0: rows.append(dict(corner=ci, note='rho<=0')); continue
        ext = [red((ang(O[0], C)-ang(O[0], A[0]))*w[0]), red((ang(O[1], A[1])-ang(O[1], C))*w[1])]
        Ps = cross2(O[0], rho[0], O[1], rho[1])
        if len(Ps) < 2: rows.append(dict(corner=ci, note='offsets do not cross')); continue
        spread = nrm(sub(Ps[0], Ps[1])); lim = min(r, spread)
        for pi_, P in enumerate(Ps):
            th = [cen((ang(O[0], C)-ang(O[0], P))*w[0]), cen((ang(O[1], P)-ang(O[1], C))*w[1])]
            reach = [sin(th[k])*rho[k] for k in (0, 1)]
            tj = [(O[k][0]+(P[0]-O[k][0])*R[k]/rho[k], O[k][1]+(P[1]-O[k][1])*R[k]/rho[k]) for k in (0, 1)]
            span = dot(sub(tj[0], P), sub(tj[1], P)); turning = sg*cr(sub(tj[0], P), sub(tj[1], P))
            m = []
            for k in (0, 1):
                o = 1-k
                PA = (O[k][0]+(A[k][0]-O[k][0])*rho[k]/R[k], O[k][1]+(A[k][1]-O[k][1])*rho[k]/R[k])
                height = sg*w[o]*(rho[o]-nrm(sub(PA, O[o])))
                clear = -height if turning <= 0 else height
                between = 2*rho[k]*sin((ext[k]-th[k])/2)
                near = clear if nrm(sub(PA, P)) <= nrm(sub(PA, Ps[1-pi_])) else between
                m.append(float((between if span <= 0 else near)/eps))
            rows.append(dict(corner=ci, cand=pi_, cornerside=bool(reach[0] >= 0 and reach[1] >= 0), reach=(float(reach[0]/eps), float(reach[1]/eps)), fit=tuple(m), setback_sum=float((R[0]*th[0]+R[1]*th[1])/eps), spread=float(spread/eps)))
    return rows
if __name__ == '__main__':
    st, e = sys.argv[1], sys.argv[2]
    Bd = open('%s_%s.bodies' % (st, e)).read().split('\n')
    for i in map(int, sys.argv[3:]):
        print('# body', i)
        for row in tab(Bd[i], float(e)): print('   ', {k: (tuple(float('%.4g' % x) for x in v) if isinstance(v, tuple) else v) for k, v in row.items()})
