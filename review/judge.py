"""An exact judge of the drawn loops (review2_10614.rs), at 240 bits.

Each edge is taken as the kernel holds it: a line between its stored
vertices; a circle about its stated centre at its stated radius; an ellipse
moved until the point at the stored start's phase is that start. Crossings
come from the roots of a polynomial in z = exp(i E).
usage: judge.py FILE EPS [verbose]"""
import sys, math, collections, re
from multiprocessing import Pool
import flint
from flint import arb, acb, acb_poly, ctx
ctx.prec = 240
A = lambda x: arb(float(x))
PI2 = 2 * math.pi

def seg_of(tok):
    k, *n = tok.split(); return k, [float(x) for x in n]

class Held:
    def __init__(s, k, n, end):
        s.k = k; s.a = (A(n[0]), A(n[1])); s.b = (A(end[0]), A(end[1]))
        if k == 'L':
            s.d = (s.b[0] - s.a[0], s.b[1] - s.a[1]); s.fa = (n[0], n[1]); s.fd = (end[0]-n[0], end[1]-n[1]); return
        if k == 'C':
            s.c = (A(n[2]), A(n[3])); s.u = (A(1), A(0)); s.p, s.q, s.w = A(n[4]), A(n[4]), n[5]
            x, y = s.a[0] - s.c[0], s.a[1] - s.c[1]; r = (x*x + y*y).sqrt(); s.ph = (x / r, y / r)
        else:
            s.c = (A(n[2]), A(n[3])); u = (A(n[4]), A(n[5])); l = (u[0]*u[0] + u[1]*u[1]).sqrt()
            s.u = (u[0]/l, u[1]/l); s.p, s.q, s.w = A(n[6]), A(n[7]), n[8]
            x, y = s.a[0]-s.c[0], s.a[1]-s.c[1]
            vx, vy = (x*s.u[0]+y*s.u[1])/s.p, (y*s.u[0]-x*s.u[1])/s.q
            m = (vx*vx+vy*vy).sqrt(); rise = (m-1)*m; asp = s.p/s.q
            sx = rise/(vx*vx+(vy*asp)*(vy*asp)); sy = rise/(vy*vy+(vx/asp)*(vx/asp))
            fx, fy = vx*(1-sx), vy*(1-sy); l = (fx*fx+fy*fy).sqrt(); s.ph = (fx/l, fy/l)
            e = s.xy(*s.ph); s.c = (s.c[0]+s.a[0]-e[0], s.c[1]+s.a[1]-e[1])
        s.t0 = math.atan2(float(s.ph[1]), float(s.ph[0]))
    def xy(s, co, si):
        x, y = s.p*co, s.q*si
        return s.c[0]+x*s.u[0]-y*s.u[1], s.c[1]+x*s.u[1]+y*s.u[0]
    def turned(s, co, si):
        "sweep from the start to the phase (cos, sin), in [0, 2pi) of its own sense, as arb"
        c = co*s.ph[0]+si*s.ph[1]; d = si*s.ph[0]-co*s.ph[1]
        if s.w < 0: d = -d
        t = arb.atan2(d, c)
        return t if float(t) >= -1e-30 else t + 2*arb.pi()
    def of(s, x, y):
        "the phase vector of a point on the carrier"
        x, y = x-s.c[0], y-s.c[1]
        return (x*s.u[0]+y*s.u[1])/s.p, (y*s.u[0]-x*s.u[1])/s.q
    def par(s, x, y):
        "fraction of the span at a point of the carrier"
        if s.k == 'L':
            l = s.d[0]*s.d[0]+s.d[1]*s.d[1]
            return float(((x-s.a[0])*s.d[0]+(y-s.a[1])*s.d[1])/l)
        return float(s.turned(*s.of(x, y))/abs(A(s.w)))
    def at(s, t):
        if s.k == 'L': return s.a[0]+s.d[0]*A(t), s.a[1]+s.d[1]*A(t)
        th = A(s.w)*A(t); c, n = th.cos(), th.sin()
        return s.xy(s.ph[0]*c-s.ph[1]*n, s.ph[1]*c+s.ph[0]*n)
    def off(s, x, y):
        "first-order distance off the carrier, signed; over the size it saturates"
        if s.k == 'L':
            l = (s.d[0]*s.d[0]+s.d[1]*s.d[1]).sqrt()
            return float((s.d[0]*(y-s.a[1])-s.d[1]*(x-s.a[0]))/l)
        vx, vy = s.of(x, y); f = vx*vx+vy*vy-1
        g = ((vx/s.p)*(vx/s.p)+(vy/s.q)*(vy/s.q)).sqrt()*2
        return float(f/g)

def poly(e, o):
    "o's equation along e, in z = exp(i E)"
    # x = c + p cos u - q sin u'
    h = acb(arb(1)/2); I = acb(0, 1)
    co = acb_poly([h, 0, h]); si = acb_poly([I*h, 0, -I*h]); z = acb_poly([0, 1])
    X = z*acb(e.c[0]) + co*acb(e.p*e.u[0]) - si*acb(e.q*e.u[1])
    Y = z*acb(e.c[1]) + co*acb(e.p*e.u[1]) + si*acb(e.q*e.u[0])
    if o.k == 'L':
        return (Y - z*acb(o.a[1]))*acb(o.d[0]) - (X - z*acb(o.a[0]))*acb(o.d[1])
    x, y = X - z*acb(o.c[0]), Y - z*acb(o.c[1])
    vx = (x*acb(o.u[0])+y*acb(o.u[1]))*acb(1/o.p); vy = (y*acb(o.u[0])-x*acb(o.u[1]))*acb(1/o.q)
    return vx*vx+vy*vy-z*z

def crossings(e, o):
    "the points where the carriers meet, both reals to 1e-40"
    if e.k == 'L' and o.k == 'L':
        d = e.d[0]*o.d[1]-e.d[1]*o.d[0]
        if d.contains(0): return []
        t = ((o.a[0]-e.a[0])*o.d[1]-(o.a[1]-e.a[1])*o.d[0])/d
        return [(e.a[0]+e.d[0]*t, e.a[1]+e.d[1]*t)]
    if e.k == 'L': e, o = o, e
    P = poly(e, o)
    P = acb_poly([acb(c.real.mid(), c.imag.mid()) for c in P.coeffs()])
    try: rs = P.roots(tol=arb(2)**-160, maxprec=2000)
    except Exception: return None
    out = []
    for r in rs:
        m = float(abs(r)-1) if False else float((r.real*r.real+r.imag*r.imag).sqrt()-1)
        if abs(m) < 1e-28: out.append(e.xy(r.real.mid(), r.imag.mid()))
    return out

def judge(line):
    tag, f, i, r, data = line.rstrip('\n').split('|')
    segs = [seg_of(t) for t in data.split(';') if t]
    n = len(segs)
    H = [Held(k, v, segs[(j+1) % n][1][:2]) for j, (k, v) in enumerate(segs)]
    found = []; unread = False
    for a in range(n):
        for b in range(a+1, n):
            pts = crossings(H[a], H[b])
            if pts is None: unread = True; continue
            shared = []
            if b == a+1: shared.append(H[b].a)
            if (b+1) % n == a: shared.append(H[a].a)
            for x, y in pts:
                pa, pb = H[a].par(x, y), H[b].par(x, y)
                if not (0 <= pa <= 1 and 0 <= pb <= 1): continue
                d = min([float(((x-v[0])**2+(y-v[1])**2).sqrt()) for v in shared], default=math.inf)
                # how far each runs off the other, either side of the point, to
                # its next crossing or its end: the least of the four extremes
                deep = []
                for (s, o, u) in ((H[a], H[b], pa), (H[b], H[a], pb)):
                    others = [s.par(*q) for q in pts]
                    others = [t for t in others if 0 < t < 1 and abs(t-u) > 1e-25]
                    lo = max([t for t in others if t < u], default=0.); hi = min([t for t in others if t > u], default=1.)
                    m = []
                    for z in (lo, hi):
                        m.append(max(abs(o.off(*s.at(u+(z-u)*k))) for k in (.001, .01, .05, .2, .5, .8, 1.)))
                    deep.append(m)
                found.append((d, max(min(deep[0]), min(deep[1])), max(max(deep[0]), max(deep[1])), a, b))
    return tag, f, i, r, found, unread, line

if __name__ == '__main__':
    path, eps = sys.argv[1], float(sys.argv[2]); K = 10*eps
    lines = open(path).read().splitlines()
    def cls(fnd):
        # wrong: a crossing past the corner's band whose far side runs past the band
        w = [c for c in fnd if c[0] > K and c[2] > K]
        if w: return 'crosses'
        w = [c for c in fnd if c[0] > K]
        if w: return 'crosses, under 10e deep'
        return 'sound'
    T = collections.Counter(); show = collections.defaultdict(list)
    head = lambda s: re.split(r'[({:]', s)[0]
    with Pool(4) as p:
        for tag, f, i, r, fnd, un, line in p.imap(judge, lines, 64):
            c = cls(fnd) + (' ?' if un else '')
            for lane, a in (('f64', f), ('Ival', i), ('turned', r)):
                T[(lane, c, head(a))] += 1
                if c == 'crosses' and a == 'VALID':
                    w = [x for x in fnd if x[0] > K and x[2] > K]
                    show[lane].append((tag, [(x[0]/eps, x[1]/eps, x[2]/eps) + x[3:] for x in w], line))
                elif lane == 'f64' and c == 'sound' and a != 'VALID' : show['refused '+head(a)].append((tag, [(x[0]/eps, x[2]/eps) for x in fnd], line))
    for k, v in sorted(T.items()): print(v, *k, sep='\t')
    for k, v in show.items():
        print('##', k, len(v))
        for x in v[: (12 if len(sys.argv) > 3 else 5)]: print('  ', x[0], x[1], x[2][:900] if len(sys.argv) > 3 else '')
