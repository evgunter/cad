"""Throwaway probe: a well-posed f64 form of the torus gap, and references.
The decided quantity: m = min over core angle, branch and level of
    mu = max(|D - L|, |G'| / C)
D the spine distance, G = D^2, C a bound on how far G' moves per metre the
pose moves, so both terms are lengths that move at most ~1 m per metre of pose.
"""
import math, re
from mpmath import mp, mpf
mp.dps = 60

class FA:
    name = 'f64'
    conv = staticmethod(float); sqrt = staticmethod(math.sqrt)
    sin = staticmethod(math.sin); cos = staticmethod(math.cos)
    tau = 2 * math.pi
class MA:
    name = 'mp'
    conv = staticmethod(lambda x: mpf(x)); sqrt = staticmethod(mp.sqrt)
    sin = staticmethod(mp.sin); cos = staticmethod(mp.cos)
    tau = 2 * mp.pi

def dot(a, b): return a[0]*b[0] + a[1]*b[1] + a[2]*b[2]
def cross(a, b): return (a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0])
def add(a, b): return (a[0]+b[0], a[1]+b[1], a[2]+b[2])
def sub(a, b): return (a[0]-b[0], a[1]-b[1], a[2]-b[2])
def mul(a, s): return (a[0]*s, a[1]*s, a[2]*s)

class Pose:
    """c,a,u: core frame; R; kind in LINE/CIRCLE/CONE; o,d: spine axis line;
    r2 (circle), cs,sn (cone); ra,rb; zero,esc; today: today's verdict."""
    def __init__(s, **k): s.__dict__.update(k)
    def key(s):
        return (s.c, s.a, s.u, s.R, s.kind, s.o, s.d, getattr(s,'r2',None), getattr(s,'cs',None), s.ra, s.rb, s.zero)

NUM = r'(-?(?:\d+\.?\d*(?:e-?\d+)?|inf|NaN))'
V3 = r'\{ x: %s, y: %s, z: %s \}' % (NUM, NUM, NUM)
def parse(line):
    m = re.search(r'GAPDUMP c=Point3 %s a=Vec3 %s u=Vec3 %s R=%s (LINE|CIRCLE|CONE) o=Point3 %s d=Vec3 %s(.*?) ra=%s rb=%s zero=%s esc=%s verdict=(\S+)' % (V3, V3, V3, NUM, V3, V3, NUM, NUM, NUM, NUM), line)
    if not m: return None
    g = m.groups(); f = lambda i: tuple(float(x) for x in g[i:i+3])
    p = Pose(c=f(0), a=f(3), u=f(6), R=float(g[9]), kind=g[10], o=f(11), d=f(14),
             ra=float(g[18]), rb=float(g[19]), zero=float(g[20]), esc=float(g[21]), today=g[22][0])
    ex = g[17]
    if p.kind == 'CIRCLE': p.r2 = float(re.search(r'r2=%s' % NUM, ex).group(1))
    if p.kind == 'CONE':
        p.cs = float(re.search(r'cos=%s' % NUM, ex).group(1)); p.sn = float(re.search(r'sin=%s' % NUM, ex).group(1))
    return p

class Ctx:
    """The pose read into one arithmetic, re-posed about the core centre."""
    def __init__(s, P, A, repose=True):
        cv = A.conv; s.A = A; s.P = P
        v3 = lambda t: tuple(cv(x) for x in t)
        s.a, s.u, s.d = v3(P.a), v3(P.u), v3(P.d)
        s.v = cross(s.a, s.u)
        s.R = cv(P.R); s.kind = P.kind
        if repose:
            e = sub(v3(P.c), v3(P.o))          # one subtraction of stored coordinates
            if P.kind == 'LINE':
                e = sub(e, mul(s.d, dot(e, s.d)))   # the line's own origin slid to the centre's foot
            s.e = e; s.c0 = None
        else:
            s.e = None; s.c0 = v3(P.c); s.o0 = v3(P.o)
        if P.kind == 'CIRCLE': s.r2 = cv(P.r2)
        if P.kind == 'CONE': s.cs = cv(P.cs); s.sn = cv(P.sn)
        ra, rb = cv(P.ra), cv(P.rb)
        s.levels = (ra + rb, abs(ra - rb))
        s.branches = (False,) if P.kind == 'LINE' else (False, True)
        s.reads = 0

    def read(s, far, phi):
        s.reads += 1
        A = s.A; R = s.R; d = s.d
        cs, sn = A.cos(phi), A.sin(phi)
        rad = add(mul(s.u, cs), mul(s.v, sn))
        if s.e is not None: w = add(s.e, mul(rad, R))
        else: w = sub(add(s.c0, mul(rad, R)), s.o0)
        dp = mul(add(mul(s.u, -sn), mul(s.v, cs)), R)
        ddp = mul(rad, -R)
        flat = lambda x: sub(x, mul(d, dot(x, d)))
        Pw, Pdp, Pddp = flat(w), flat(dp), flat(ddp)
        S0 = dot(Pw, Pw); S1 = 2 * dot(Pw, Pdp); S2 = 2 * (dot(Pdp, Pdp) + dot(Pw, Pddp))
        rho = A.sqrt(S0)
        if s.kind == 'LINE':
            D = rho
            pm = A.sqrt(dot(Pdp, Pdp))
            return dict(D=D, G=S0, G1=S1, G2=S2, C=2 * (pm + 2 * D), rho=None, reach=D, pm=pm)
        if rho == 0:
            return dict(D=None, rho=rho)
        r1 = S1 / (2 * rho); r2_ = S2 / (2 * rho) - S1 * S1 / (4 * rho * rho * rho)
        h, h1, h2 = dot(w, d), dot(dp, d), dot(ddp, d)
        if s.kind == 'CIRCLE':
            ac = rho + (s.r2 if far else -s.r2)
            G = ac * ac + h * h; D = A.sqrt(G)
            G1 = 2 * (ac * r1 + h * h1)
            G2 = 2 * (r1 * r1 + ac * r2_ + h1 * h1 + h * h2)
            tau = mul(cross(d, Pw), 1 / rho)
            acr = dp_m = sub(dp, mul(tau, dot(dp, tau) / dot(tau, tau)))
            pm = A.sqrt(dot(dp_m, dp_m))
            return dict(D=D, G=G, G1=G1, G2=G2, C=2 * (pm + R * abs(ac) / rho + 2 * D), rho=rho,
                        reach=A.sqrt(dot(w, w)), pm=pm, ac=abs(ac))
        tilt = -s.sn if far else s.sn
        g = rho * s.cs - tilt * h; g1 = r1 * s.cs - tilt * h1; g2 = r2_ * s.cs - tilt * h2
        D = abs(g)
        return dict(D=D, G=g * g, G1=2 * g * g1, G2=2 * (g1 * g1 + g * g2),
                    C=2 * (abs(g1) + D * (2 + R * s.cs / rho)), rho=rho, reach=D, pm=abs(g1))

    def third(s, r, reach, esc):
        R = s.R; far = r['reach'] + reach
        if s.kind == 'LINE': return 2 * R * (3 * R + far)
        lo = r['rho'] - reach
        if not lo >= esc: return None
        rho3 = (3*R*R + lo*R) / lo + 3*R*(R*R + lo*R) / (lo*lo) + 3*R*R*R / (lo*lo)
        if s.kind == 'CIRCLE': return 2 * far * R + 2 * s.r2 * rho3
        g2b = s.cs * (2*R*R/lo + R) + s.sn * R
        g3b = s.cs * rho3 + s.sn * R
        return 2 * (3 * R * g2b + far * g3b)

    def cmax(s, r, reach):
        R = s.R; Dh = r['D'] + reach
        if s.kind == 'LINE': return 2 * (min(R, r['pm'] + reach) + 2 * Dh)
        lo = r['rho'] - reach
        turn = reach * (1 + R / lo)          # how far p' components move over the cell
        pm = min(R, r['pm'] + turn)
        if s.kind == 'CIRCLE': return 2 * (pm + R * (r['ac'] + reach) / lo + 2 * Dh)
        g2b = s.cs * (2 * R * R / lo + R) + s.sn * R
        return 2 * (min(R, r['pm'] + g2b * (reach / R)) + Dh * (2 + R * s.cs / lo))

    def single(s, r, w, esc, thr, zero):
        """The cell padded to twice its width holds at most one critical point (G'' definite, as a
        length). 'clear': its value, if it is there, stands past `thr` from both levels. 'tangent':
        it is there (G' vanishes well inside the padded cell) and its value is within zero of a level."""
        A = s.A; R = s.R; W = 2 * w; reach = R * W
        third = s.third(r, reach, esc)
        if third is None: return None
        klo = abs(r['G2']) - third * W; khi = abs(r['G2']) + third * W
        if not klo > 0: return None
        if klo / s.c2max(r, reach) < esc: return None
        g1 = abs(r['G1'])
        a, b = g1 * g1 / (2 * khi), g1 * g1 / (2 * klo)
        if r['G2'] > 0: glo, ghi = r['G'] - b, r['G'] - a
        else: glo, ghi = r['G'] + a, r['G'] + b
        dlo = A.sqrt(glo) if glo > 0 else 0 * R; dhi = A.sqrt(ghi) if ghi > 0 else 0 * R
        if all(L <= dlo - thr or L >= dhi + thr for L in s.levels): return 'clear'
        if g1 <= klo * 1.5 * w and any(dlo >= L - zero and dhi <= L + zero for L in s.levels): return 'tangent'
        return None

    def mu(s, r):
        """The decided length at one reading, and its nearer level."""
        if r['D'] is None: return None
        H = abs(r['G1']) / r['C'] if r['C'] > 0 else 0 * r['D']
        return min(max(abs(r['D'] - L), H) for L in s.levels)

    def mu_sum(s, r):
        if r['D'] is None: return None
        H = abs(r['G1']) / r['C'] if r['C'] > 0 else 0 * r['D']
        return min(abs(r['D'] - L) + H for L in s.levels)

    def c2max(s, r, reach):
        """A bound on how far G'' moves per metre of pose, over the cell (crude for circle and cone)."""
        R = s.R; Dh = r['D'] + reach
        if s.kind == 'LINE': return 2 * (2 * min(R, r['pm'] + reach) + R + Dh)
        lo = r['rho'] - reach; a = 1 + R / lo
        if s.kind == 'CIRCLE': return 4 * (R + Dh + r['reach'] + reach) * a * a * (1 + s.r2 / lo)
        return 4 * (R + Dh) * a * a

GAP_START, GAP_CELLS = 32, 1 << 14

def sweep(P, A=FA, repose=True, polish=True, rule3=True):
    """-> (verdict 'T'|'Z'|'U', info dict)."""
    s = Ctx(P, A, repose)
    zero, esc = A.conv(P.zero), A.conv(P.esc)
    R = s.R
    piece = A.tau / GAP_START
    stack = [(k, 0) for k in range(GAP_START - 1, -1, -1)]   # (index at depth, depth): corners are stations
    spent = 0; held = None; best = None
    thr = esc            # what a cell must stand past to be dropped: esc until a reading rules transverse out
    def see(r, phi):
        nonlocal best, thr
        val = s.mu(r)
        if val is not None:
            if best is None or val < best[0]: best = (val, phi)
            if val < esc: thr = zero
    while stack:
        k, dep = stack.pop(); spent += 1
        w = piece / (2 << dep)
        m = piece * (2 * k + 1) / (2 << dep)
        reach = R * w
        opened = False
        for far in s.branches:
            r = s.read(far, m)
            if r['D'] is None: opened = True; continue
            see(r, m)
            D = r['D']
            if max(D, s.levels[1]) <= zero:      # the least distance is a critical value, at most D
                return 'Z', dict(phi=m, mu=max(D, s.levels[1]), cells=spent, reads=s.reads, far=far, rule='least')
            if min(abs(D - L) for L in s.levels) - reach >= thr: continue
            third = s.third(r, reach, esc)
            if third is None: opened = True; continue
            G, G1, G2 = r['G'], r['G1'], r['G2']
            sw = abs(G1) * w + abs(G2) * w * w / 2 + third * w * w * w / 6
            glo = G - sw; dlo = A.sqrt(glo) if glo > 0 else 0 * G; dhi = A.sqrt(G + sw)
            slope = (abs(G1) - abs(G2) * w - third * w * w / 2) / s.cmax(r, reach)
            if slope >= thr: continue
            if min(max(L - dhi, dlo - L) for L in s.levels) >= thr: continue
            one = s.single(r, w, esc, thr, zero) if rule3 else None
            if one == 'clear': continue
            if one == 'tangent':
                return 'Z', dict(phi=m, mu=None, cells=spent, reads=s.reads, far=far, rule='turn')
            opened = True
            if polish and s.levels[1] <= zero:
                # a descent of G from the reading: Newton steps, kept while G falls (a flat valley
                # converges by a fixed ratio, so the steps are many and cheap)
                phi = m; rr = r
                for _ in range(60):
                    if rr['D'] is None or not rr['G2'] > 0: break
                    step = rr['G1'] / rr['G2']
                    if abs(phi - step - m) > 4 * w: break
                    nxt = s.read(far, phi - step)
                    if nxt['D'] is None: break
                    see(nxt, phi - step)
                    if max(nxt['D'], s.levels[1]) <= zero:
                        return 'Z', dict(phi=phi - step, mu=nxt['D'], cells=spent, reads=s.reads, far=far, rule='least')
                    if not nxt['G'] < rr['G']: break
                    phi = phi - step; rr = nxt
        if not opened: continue
        if spent >= GAP_CELLS:
            return 'U', dict(why='budget', cells=spent, reads=s.reads, best=best)
        if 4 * reach <= zero:
            held = held or dict(why='floor', phi=m)
            continue
        stack.append((2 * k + 1, dep + 1)); stack.append((2 * k, dep + 1))
    if held:
        held.update(cells=spent, reads=s.reads, best=best); return 'U', held
    if thr != esc:
        return 'U', dict(why='in band', cells=spent, reads=s.reads, best=best)
    return 'T', dict(cells=spent, reads=s.reads, best=best)

def load(paths):
    seen = {}; out = []
    for p in paths:
        import gzip
        for line in (gzip.open(p, 'rt', errors='replace') if p.endswith('.gz') else open(p, errors='replace')):
            if 'GAPDUMP' not in line: continue
            q = parse(line)
            if q is None: continue
            k = q.key()
            if k in seen: continue
            seen[k] = q; q.src = p.split('/')[-1]; out.append(q)
    return out

import heapq
def minimize(P, A=FA, tol_frac=0.02, budget=200000):
    """Branch and bound on mu over the turn: (upper, phi, far, lower)."""
    s = Ctx(P, A); R = s.R; zero = A.conv(P.zero)
    piece = A.tau / GAP_START
    heap = []; best = (None, None, None); n = 0
    def push(k, dep):
        nonlocal best, n
        w = piece / (2 << dep); m = piece * (2 * k + 1) / (2 << dep); reach = R * w
        lbs = []
        for far in s.branches:
            r = s.read(far, m)
            if r['D'] is None: lbs.append(0.0); continue
            v = s.mu(r)
            if best[0] is None or v < best[0]: best = (v, m, far)
            val = [abs(r['D'] - L) - reach for L in s.levels]
            third = s.third(r, reach, 0 * R + 1e-300)
            if third is None: lbs.append(max(min(val), 0)); continue
            sw = abs(r['G1']) * w + abs(r['G2']) * w * w / 2 + third * w * w * w / 6
            glo = r['G'] - sw; dlo = A.sqrt(glo) if glo > 0 else 0 * R; dhi = A.sqrt(r['G'] + sw)
            slope = (abs(r['G1']) - abs(r['G2']) * w - third * w * w / 2) / s.cmax(r, reach)
            lbs.append(min(max(slope, v1, max(L - dhi, dlo - L)) for v1, L in zip(val, s.levels)))
        n += 1
        heapq.heappush(heap, (min(lbs), n, k, dep))
    for k in range(GAP_START): push(k, 0)
    while heap and n < budget:
        lb, _, k, dep = heapq.heappop(heap)
        tol = max(tol_frac * zero, tol_frac * best[0])
        if lb >= best[0] - tol:
            return dict(m=best[0], phi=best[1], far=best[2], lower=lb, n=n)
        push(2 * k, dep + 1); push(2 * k + 1, dep + 1)
    return dict(m=best[0], phi=best[1], far=best[2], lower=heap[0][0] if heap else best[0], n=n)

def mu_mp(P, far, phi):
    S = Ctx(P, MA); v = S.mu(S.read(far, mpf(phi)))
    return v if v is not None else mpf(0)
