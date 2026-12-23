"""Poses made to break the form, each kind, at three eps."""
import math, random, copy
import gapform as g, ref
K = 10.0
def unit(v):
    n = math.sqrt(sum(x*x for x in v)); return tuple(x/n for x in v)
def rot(axis, ang):
    x, y, z = unit(axis); c, s = math.cos(ang), math.sin(ang); C = 1 - c
    return ((c+x*x*C, x*y*C-z*s, x*z*C+y*s), (y*x*C+z*s, c+y*y*C, y*z*C-x*s), (z*x*C-y*s, z*y*C+x*s, c+z*z*C))
def app(M, v): return tuple(sum(M[i][j]*v[j] for j in range(3)) for i in range(3))
def place(P, rng, far=0.0):
    """A rigid motion of the whole pose: a random rotation, a shift `far` metres off."""
    M = rot((rng.gauss(0,1), rng.gauss(0,1), rng.gauss(0,1)), rng.uniform(0, 6.28))
    t = tuple(far * x for x in unit((rng.gauss(0,1), rng.gauss(0,1), rng.gauss(0,1))))
    Q = copy.copy(P)
    Q.c = g.add(app(M, P.c), t); Q.o = g.add(app(M, P.o), t)
    Q.a = unit(app(M, P.a)); Q.d = unit(app(M, P.d))
    u = app(M, P.u); u = g.sub(u, g.mul(Q.a, g.dot(u, Q.a))); Q.u = unit(u)
    return Q
def base(kind, R, o, d, eps, **k):
    return g.Pose(c=(0.0,0.0,0.0), a=(0.0,0.0,1.0), u=(1.0,0.0,0.0), R=R, kind=kind, o=tuple(o), d=unit(d),
                  ra=1.0, rb=0.5, zero=eps, esc=K*eps, today='?', **k)
def crossing(kind, R, theta, psi, off, slide, r2, turn, eps):
    """A spine through the core point (R,0,0), `off` metres along the common normal, its tangent
    there at `theta` to the core's."""
    t = (0.0, 1.0, 0.0); e = (math.cos(psi), 0.0, math.sin(psi))
    d = unit(g.add(g.mul(t, math.cos(theta)), g.mul(e, math.sin(theta))))
    n = unit(g.cross(d, t)) if abs(math.sin(theta)) > 1e-12 else (-math.sin(psi), 0.0, math.cos(psi))
    q = g.add((R, 0.0, 0.0), g.mul(n, off))
    if kind == 'LINE':
        return base('LINE', R, g.add(q, g.mul(d, slide)), d, eps)
    # a circle through q with tangent d: its centre r2 along m, m square to d
    m0 = unit(g.cross(d, n)); m = unit(g.add(g.mul(m0, math.cos(turn)), g.mul(n, math.sin(turn))))
    return base('CIRCLE', R, g.sub(q, g.mul(m, r2)), g.cross(d, m), eps, r2=r2)
def with_levels(P, v, k, which, rng):
    """Radii that put a level at v + k*eps."""
    Q = copy.copy(P); L = v + k * P.zero
    if P.kind == 'CONE': Q.ra, Q.rb = max(L, 0.0), 0.0; return Q
    if which == 0:
        f = rng.uniform(0.2, 0.8); Q.ra, Q.rb = L * f, L - L * f
    else:
        b = rng.uniform(0.3, 2.0) * P.R * 0.2; Q.ra, Q.rb = b + L, b
    return Q
KS = [0.0, 0.5, -0.5, 0.9, 1.1, -1.1, 3.0, -3.0, 9.0, 11.0, -11.0, 30.0]
def random_pose(kind, rng, eps):
    R = 10 ** rng.uniform(-1, 2.5)
    o = [rng.uniform(-2, 2) * R for _ in range(3)]; d = [rng.gauss(0, 1) for _ in range(3)]
    if kind == 'LINE': return base(kind, R, o, d, eps)
    if kind == 'CIRCLE': return base(kind, R, o, d, eps, r2=R * 10 ** rng.uniform(-1, 1))
    al = rng.choice([0.03, 0.3, 0.8, 1.4]); return base(kind, R, o, d, eps, cs=math.cos(al), sn=math.sin(al))
def crit_values(P):
    r = ref.reference(P); return r
def gen(eps, seed, n_each=6):
    rng = random.Random(seed); out = []
    def emit(P, tag, far=None):
        for f in ([0.0, 1e3, 1e6] if far is None else far):
            Q = place(P, rng, f); Q.tag = tag + ('' if f == 0 else ' far%g' % f); out.append(Q)
    for kind in ('LINE', 'CIRCLE', 'CONE'):
        # 1. a level set on a critical value of a random pose, off by k eps
        for _ in range(n_each):
            P = random_pose(kind, rng, eps); r = crit_values(P)
            for v in r['vals'][:4]:
                for k in rng.sample(KS, 4):
                    emit(with_levels(P, v, k, rng.randrange(2), rng), 'level on a critical value k=%g' % k, far=[0.0, rng.choice([1e3, 1e6])])
        # 2. nearly merging critical points: slide the spine until two critical points meet
        for _ in range(n_each):
            P = random_pose(kind, rng, eps); mv = unit([rng.gauss(0, 1) for _ in range(3)])
            def at(t):
                Q = copy.copy(P); Q.o = g.add(P.o, g.mul(mv, t)); return Q
            def count(t):
                r = crit_values(at(t)); return sum(1 for c in r['crit'] if c[2] == 'G1' and not c[0])
            ts = [P.R * 0.05 * i for i in range(60)]; cs = [count(t) for t in ts]
            hit = next((i for i in range(59) if cs[i] != cs[i + 1]), None)
            if hit is None: continue
            a, b, ca = ts[hit], ts[hit + 1], cs[hit]
            for _ in range(45):
                m = (a + b) / 2
                if count(m) == ca: a = m
                else: b = m
            hi = a if ca > cs[hit + 1] else b      # the side with the pair
            r = crit_values(at(hi)); roots = sorted(c[1] for c in r['crit'] if c[2] == 'G1' and not c[0])
            if len(roots) < 2: continue
            i = min(range(len(roots)), key=lambda i: (roots[(i + 1) % len(roots)] - roots[i]) % (2 * math.pi))
            phif = roots[i] + ((roots[(i + 1) % len(roots)] - roots[i]) % (2 * math.pi)) / 2
            for dt in (0.0, 1e-13, -1e-13, 1e-9, -1e-9, 1e-6, -1e-6, 1e-4, -1e-4):
                Q = at(hi + dt * P.R * (1 if hi == b else -1)); s = g.Ctx(Q, g.FA); v = s.read(False, phif)['D']
                for k in rng.sample(KS, 3):
                    emit(with_levels(Q, v, k, rng.randrange(2), rng), 'merging critical points dt=%g k=%g' % (dt, k), far=[0.0])
    # 3. cores crossing or nearly so; equal and nearly equal radii; a level near zero
    for kind in ('LINE', 'CIRCLE'):
        for theta in (1.5707963, 0.7, 0.1, 1e-3, 1e-6, 0.0):
            for off in (0.0, 0.3, 0.9, 1.1, 4.638, 9.33, 11.0, 49.0, 1e3):
                for dl in (0.0, 0.5, 2.0, 9.0, 11.0, 30.0, 1e4):
                    if rng.random() > 0.35: continue
                    R = 10 ** rng.uniform(0, 2.5)
                    P = crossing(kind, R, theta, rng.uniform(0, 3.14), off * eps, rng.choice([0.0, 0.0, 100.0]) * R, R * 10 ** rng.uniform(-0.7, 0.7), rng.uniform(0, 6.28), eps)
                    b = rng.uniform(0.02, 0.3) * R; P.ra, P.rb = b + dl * eps, b
                    emit(P, 'cores crossing theta=%g off=%g eps, radii differ %g eps' % (theta, off, dl), far=[0.0, rng.choice([1e3, 1e6])])
    # 4. cone: apex on or near the core, core through the axis, a near-flat and a needle cone
    for _ in range(4 * n_each):
        R = 10 ** rng.uniform(0, 2); al = rng.choice([0.02, 0.3, 0.785, 1.5])
        d = unit([rng.gauss(0, 1) for _ in range(3)])
        back = rng.choice([0.0, 1e-9, 1e-3, 1.0]) * R
        apex = g.sub((R, 0.0, 0.0), g.mul(d, back))
        apex = g.add(apex, g.mul(unit([rng.gauss(0, 1) for _ in range(3)]), rng.choice([0.0, eps, 30 * eps])))
        P = base('CONE', R, apex, d, eps, cs=math.cos(al), sn=math.sin(al)); r = crit_values(P)
        for v in r['vals'][:3]:
            for k in rng.sample(KS, 2):
                emit(with_levels(P, v, k, 0, rng), 'cone, core through the axis %g back from the apex, k=%g' % (back, k), far=[0.0])
    # 5. nearly coaxial: every critical point nearly merged
    for kind in ('LINE', 'CIRCLE', 'CONE'):
        for tilt in (1e-12, 1e-9, 1e-6, 1e-3):
            for sh in (0.0, 1e-9, 1e-6):
                R = 10 ** rng.uniform(0, 2); d = (math.sin(tilt), 0.0, math.cos(tilt)); o = (sh * R, 0.0, 0.3 * R)
                ex = dict(r2=0.6 * R) if kind == 'CIRCLE' else (dict(cs=math.cos(0.4), sn=math.sin(0.4)) if kind == 'CONE' else {})
                P = base(kind, R, o, d, eps, **ex); r = crit_values(P)
                for v in r['vals'][:2]:
                    for k in (0.0, 3.0, 30.0):
                        emit(with_levels(P, v, k, 0, rng), 'nearly coaxial tilt=%g shift=%g k=%g' % (tilt, sh, k), far=[0.0])
    return out
