"""Truth of a spheroid face's area and flux and every rate, by integrals over its planes' circles.
Reads no kernel code. Unit space p, spheroid X = c + Q a D p, D = diag(1,1,k)."""
import sys, json
from flint import arb, ctx
ctx.prec = 230
N = 20
GL = [arb.legendre_p_root(N, i, weight=True) for i in range(N)]
GL = [(x.mid(), w.mid()) for x, w in GL]
PI = arb.pi()
Z, O = arb(0), arb(1)
def dot(a, b): return a[0]*b[0]+a[1]*b[1]+a[2]*b[2]
def cross(a, b): return [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
def add(*v): return [sum((x[i] for x in v), Z) for i in range(3)]
def mul(s, v): return [s*x for x in v]
def m(x): return x.mid() if isinstance(x, arb) else arb(x)
class El:
    """w, W, V at ratio k"""
    def __init__(s, k):
        s.k, s.q = k, 1-k*k
        s.round = bool(s.q == 0)
        s.W1, s.V1 = s.WV(O)
    def WV(s, z):
        if s.round: return z, z-z**3/3
        p = s.k*s.k; w = (p+s.q*z*z).sqrt()
        if s.q > 0:
            r = s.q.sqrt(); J0 = (r*z/s.k).asinh()/r
        else:
            r = (-s.q).sqrt(); J0 = (r*z/s.k).atan2(w/s.k) if False else arb.atan2(r*z/s.k, w/s.k)/r
        W = (z*w+p*J0)/2; J2 = (W-p*J0)/s.q
        return W, s.k*(J0-J2)
def gauss(f, a, b, n):
    h = (b-a)/2; c = (a+b)/2; tot = None
    for x, w in GL:
        v = f(c+h*x)
        if tot is None: tot = [w*y for y in v]
        else: tot = [t+w*y for t, y in zip(tot, v)]
    return [(h*t).mid() for t in tot]
def adapt(f, a, b, n, tol=1e-24, depth=0, whole=None):
    if whole is None: whole = gauss(f, a, b, n)
    c = ((a+b)/2).mid()
    L, R = gauss(f, a, c, n), gauss(f, c, b, n)
    s = [x+y for x, y in zip(L, R)]
    if depth > 30 or max(abs(float(x-y)) for x, y in zip(s, whole)) < tol: return s
    return [x+y for x, y in zip(adapt(f, a, c, n, tol, depth+1, L), adapt(f, c, b, n, tol, depth+1, R))]
def integrate(f, a, b, tol=1e-24):
    n = max(1, int(float(b-a)/0.8)+1)
    ends = [(a+(b-a)*i/n).mid() for i in range(n+1)]
    parts = [adapt(f, ends[i], ends[i+1], N, tol) for i in range(n)]
    return [sum(x, Z) for x in zip(*parts)]
def axes(l, u):
    s, c, su, cu = l.sin(), l.cos(), u.sin(), u.cos()
    n = [s*cu, s*su, c]; lv = [-su, cu, Z]
    return n, lv, cross(n, lv)
def corner(P, Q):
    (n, _, _), d = P; (q, _, _), e = Q
    dt = dot(n, q); less = 1-dt*dt
    foot = add(mul((d-e*dt)/less, n), mul((e-d*dt)/less, q))
    return add(foot, mul(((1-dot(foot, foot))/less).sqrt(), cross(n, q)))
def arcs(planes):
    """planes [(lean,about,d)] as arb -> [(axes,d,r,t0,t1,end corner)]"""
    P = [(axes(l, u), d) for l, u, d in planes]; n = len(P); out = []
    for i, (ax, d) in enumerate(P):
        r = (1-d*d).sqrt()
        if n == 1: out.append((ax, d, r, Z, 2*PI, None)); continue
        t = lambda v: arb.atan2(dot(v, ax[2]), dot(v, ax[1]))
        a, c = corner(P[i-1], P[i]), corner(P[i], P[(i+1) % n])
        t0, t1 = t(a), t(c)
        if t1 < t0: t1 = t1+2*PI
        out.append((ax, d, r, t0.mid(), t1.mid(), c))
    return out
def convex(E, planes):
    """of the region inside these planes, over the unit sphere: area/a^2, d/dk, solid angle, S, and the plane's rates"""
    A = arcs(planes); n = len(A)
    om = 2*PI; sumW = sumV = Z; S = [Z]*3; rates = []
    for i, (ax, d, r, t0, t1, c) in enumerate(A):
        nn, lv, up = ax
        om -= d*(t1-t0)
        if c is not None:
            # the turn at the corner from this tangent to the next
            nx = A[(i+1) % n]
            T0, T1 = cross(nn, c), cross(nx[0][0], c)
            om -= arb.atan2(dot(c, cross(T0, T1)), dot(T0, T1))
        def f(t):
            s, co = t.sin(), t.cos()
            p = [nn[j]*d+r*(lv[j]*co+up[j]*s) for j in range(3)]
            v = [r*(up[j]*co-lv[j]*s) for j in range(3)]
            x, y, z = p
            h = x*x+y*y; W, V = E.WV(z); w = (E.k**2*h+z*z).sqrt()
            tw = (x*v[1]-y*v[0])
            g = tw/h
            pv = cross(p, v)
            return [(W-E.W1*z)*g, (V-E.V1*z)*g, *pv, w, w*x, w*y, w*z, O, x, y, z, x*x, x*y, x*z, y*y, y*z, z*z]
        I = integrate(f, t0, t1)
        sumW += I[0]; sumV += I[1]; S = [a+b/2 for a, b in zip(S, I[2:5])]
        l, u, _ = planes[i]
        dn = [[l.cos()*u.cos(), l.cos()*u.sin(), -l.sin()], [-l.sin()*u.sin(), l.sin()*u.cos(), Z], None]
        M = {0: [I[10], I[11], I[12]]}
        sec = [[I[13], I[14], I[15]], [I[14], I[16], I[17]], [I[15], I[17], I[18]]]
        for j in range(3):
            if j < 2:
                dA = dot(dn[j], I[6:9]); dO = dot(dn[j], I[10:13]); dS = [dot(dn[j], sec[q]) for q in range(3)]
            else:
                dA, dO, dS = -I[5], -I[9], [-I[10], -I[11], -I[12]]
            rates.append((dA, dO, dS))
    return -sumW+E.W1*om, -sumV+E.V1*om, om, S, rates
def frame(l, u):
    s, c, su, cu = l.sin(), l.cos(), u.sin(), u.cos()
    Q = [[c*cu, c*su, -s], [-su, cu, Z], [s*cu, s*su, c]]
    dl = [[-s*cu, -s*su, -c], [Z]*3, [c*cu, c*su, -s]]
    du = [[-c*su, c*cu, Z], [-cu, -su, Z], [-s*su, s*cu, Z]]
    return Q, dl, du
def rows(Q, v): return [sum((Q[i][j]*v[i] for i in range(3)), Z) for j in range(3)]
def strip(head, loops, only=None, unit=None):
    """first order: what edges moved by `off` move the area (feet) and the flux by. only=(loop,plane), unit its offset"""
    a, k = head[:2]; c = head[2:5]; Q = frame(head[5], head[6])[0]
    A = F = Z
    for li, (hole, planes, offs) in enumerate(loops):
        if only and only[0] != li: continue
        if not only and not any(any(float(x) for x in o) for o in offs): continue
        for pi, (ax, d, r, t0, t1, _) in enumerate(arcs(planes)):
            o = offs[pi] if not only else unit
            if only and only[1] != pi: continue
            if not any(float(x) for x in o): continue
            nn, lv, up = ax
            dx = [o[0]/a, o[1]/a, o[2]/(a*k)]; Qo = rows(Q, o)
            def f(t):
                s, co = t.sin(), t.cos()
                b = [nn[j]*d+r*(lv[j]*co+up[j]*s) for j in range(3)]
                v = [r*(up[j]*co-lv[j]*s) for j in range(3)]
                w = (k*k*(b[0]**2+b[1]**2)+b[2]**2).sqrt()
                mm = [b[0], b[1], b[2]/(k*k)]
                e = dot(b, dx)/dot(b, mm)
                y = [dx[j]-mm[j]*e for j in range(3)]
                X = add(c, rows(Q, [a*b[0], a*b[1], a*k*b[2]]))
                dX = rows(Q, [a*v[0], a*v[1], a*k*v[2]])
                return [-a*a*w*dot(y, nn), dot(X, cross(Qo, dX))]
            I = integrate(f, t0, t1, 1e-26 if only else 1e-34)
            sg = -1 if hole else 1
            A += sg*I[0]; F += sg*I[1]
    return A, F
def truth(case):
    head = [arb(x) for x in case['head']]
    a, k = head[:2]; c = head[2:5]; E = El(k)
    loops = [(h, [[arb(x) for x in p['n']] for p in pl], [[arb(x) for x in p['off']] for p in pl]) for h, pl in case['loops']]
    A = Ak = Om = Z; S = [Z]*3; pr = []
    if all(h for h, _, _ in loops): A, Ak, Om = 4*PI*E.W1, 4*PI*E.V1, 4*PI
    for h, planes, _ in loops:
        r = convex(E, planes); sg = -1 if h else 1
        A += sg*r[0]; Ak += sg*r[1]; Om += sg*r[2]; S = [x+sg*y for x, y in zip(S, r[3])]
        pr += [(sg*x, sg*y, [sg*q for q in z]) for x, y, z in r[4]]
    Q, dl, du = frame(head[5], head[6])
    N = lambda S: [k*S[0], k*S[1], S[2]]
    fl = lambda Om, S, Q=Q: k*a**3*Om + a*a*dot(c, rows(Q, N(S)))
    out = [[2*a*A, 3*k*a*a*Om+2*a*dot(c, rows(Q, N(S)))], [a*a*Ak, a**3*Om+a*a*dot(c, rows(Q, [S[0], S[1], Z]))]]
    nv = rows(Q, N(S))
    out += [[Z, a*a*nv[i]] for i in range(3)]
    out += [[Z, a*a*dot(c, rows(q, N(S)))] for q in (dl, du)]
    out += [[a*a*x, fl(y, z)] for x, y, z in pr]
    val = [a*a*A, fl(Om, S)]
    if any(any(p['off']) for _, pl in case['loops'] for p in pl):
        sA, sF = strip(head, loops); val = [val[0]+sA, val[1]+sF]
        h = arb(2)**-60
        for i in range(len(out)):
            def at(s):
                H = list(head); L = [(x, [list(p) for p in y], z) for x, y, z in loops]
                if i < 7: H[i] = H[i]+s*h
                else:
                    j = i-7
                    for _, pls, _ in L:
                        if j < 3*len(pls): pls[j//3][j % 3] = (pls[j//3][j % 3]+s*h); break
                        j -= 3*len(pls)
                return strip(H, L)
            u, d = at(1), at(-1)
            case.setdefault('strip', []).append([float((u[q]-d[q])/(2*h)) for q in (0, 1)])
            out[i] = [out[i][q]+(u[q]-d[q])/(2*h) for q in (0, 1)]
    if case.get('offs'):
        for li, (hh, pls, _) in enumerate(loops):
            for pi in range(len(pls)):
                for j in range(3): out.append(list(strip(head, loops, (li, pi), [O if q == j else Z for q in range(3)])))
    return val, out
if __name__ == '__main__':
    from multiprocessing import Pool
    cases = [json.loads(l) for l in open(sys.argv[1])]
    def go(c):
        try:
            v, r = truth(c)
            return {'id': c['id'], 'val': [x.mid().str(30, radius=False) for x in v], 'rate': [[x.mid().str(30, radius=False) for x in q] for q in r]}
        except Exception as e: return {'id': c['id'], 'err': repr(e)}
    with Pool(3) as p, open(sys.argv[2], 'w') as f:
        for r in p.imap(go, cases, chunksize=4): f.write(json.dumps(r)+'\n')
