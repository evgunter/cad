#!/usr/bin/env python3
"""Reviewer's oracle: a face of the unit sphere given as an intersection of
half-spaces n.x >= d (axes unit, exact in mp), stretched by k along z. Area,
solid angle and vector area by quadrature over the SINE OF THE LATITUDE of the
azimuth set the half-spaces leave there: no edge is read. The boundary loops
are written out separately for the kernel. Usage: oracle.py SEED N FAMILY"""
import sys, random
from mpmath import mp, mpf, mpc, sqrt, acos, atan2, cos, sin, pi, quad, matrix
mp.dps = 34
Z = (mpf(0), mpf(0), mpf(1))
dot = lambda a, b: sum(x * y for x, y in zip(a, b))
cross = lambda a, b: (a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0])
mul = lambda a, k: tuple(x * k for x in a)
add = lambda *v: tuple(sum(c) for c in zip(*v))
unit = lambda a: mul(a, 1 / sqrt(dot(a, a)))

def basis(n):
    if n[0] == 0 and n[1] == 0: e = (mpf(1), mpf(0), mpf(0))
    else: e = unit(cross(n, Z))
    return e, cross(n, e)

def arcs(planes, s):
    """The azimuths at sine s inside every half-space, as intervals."""
    rho = sqrt(max(1 - s*s, 0)); cuts = []; tests = []
    for n, d in planes:
        h = sqrt(n[0]**2 + n[1]**2) * rho; need = d - n[2]*s
        if h == 0 or abs(need) >= h:
            if need > 0: return []
            continue
        at, half = atan2(n[1], n[0]), acos(need / h)
        tests.append((at, half)); cuts += [at - half, at + half]
    if not tests: return [(-pi, pi)]
    cuts = sorted((c + pi) % (2*pi) - pi for c in cuts)
    cuts.append(cuts[0] + 2*pi); out = []
    for lo, hi in zip(cuts, cuts[1:]):
        m = (lo + hi) / 2
        if all(cos(m - at) > cos(half) for at, half in tests): out.append((lo, hi))
    return out

def loops_of(planes):
    """Edges (plane, t0, t1) chained by their ends; the region is on the left."""
    edges = []
    for i, (n, d) in enumerate(planes):
        e, f = basis(n); r = sqrt(1 - d*d); c = mul(n, d); ts = []; dead = False
        at = lambda t: add(c, mul(e, r*cos(t)), mul(f, r*sin(t)))
        for j, (m, g) in enumerate(planes):
            if j == i: continue
            A, B, C = r*dot(e, m), r*dot(f, m), g - d*dot(n, m); R = sqrt(A*A + B*B)
            if R <= abs(C):
                if C > 0: dead = True
                continue
            w, h = atan2(B, A), acos(C / R); ts += [w - h, w + h]
        if dead: continue
        inside = lambda t: all(dot(at(t), m) > g for j, (m, g) in enumerate(planes) if j != i)
        if not ts:
            edges.append((i, mpf(0), 2*pi, at(0), at(0), True)); continue
        ts = sorted((t % (2*pi)) for t in ts); ts.append(ts[0] + 2*pi)
        for lo, hi in zip(ts, ts[1:]):
            if hi - lo > mpf(10)**-20 and inside((lo + hi)/2): edges.append((i, lo, hi, at(lo), at(hi), False))
    loops = [[e] for e in edges if e[5]]; rest = [e for e in edges if not e[5]]
    while rest:
        lp = [rest.pop()]
        while True:
            end = lp[-1][4]
            gap = lambda p: sqrt(dot(add(p, mul(end, -1)), add(p, mul(end, -1))))
            if gap(lp[0][3]) < mpf(10)**-20: break
            nxt = [e for e in rest if gap(e[3]) < mpf(10)**-20]
            assert len(nxt) == 1, "chain"
            rest.remove(nxt[0]); lp.append(nxt[0])
        loops.append(lp)
    return loops

def turning(planes, loops):
    tot = mpf(0)
    for lp in loops:
        for e, g in zip(lp, lp[1:] + lp[:1]):
            n, d = planes[e[0]]; tot += d*(e[2]-e[1])
            if not e[5]:
                p = e[4]; a = unit(cross(n, p)); b = unit(cross(planes[g[0]][0], p))
                tot += atan2(dot(p, cross(a, b)), dot(a, b))
    return tot

def integrals(planes, loops, k):
    b = [mpf(-1), mpf(1)]
    for n, d in planes:
        h = sqrt(n[0]**2 + n[1]**2)*sqrt(1-d*d); b += [n[2]*d - h, n[2]*d + h]
    for lp in loops: b += [e[3][2] for e in lp]
    if k < mpf(1)/2: b += [s*k*m for s in (-1, 1) for m in (0, 1, 3, 10, 40)]
    if k > 2: b += [s*(1 - m/k**2) for s in (-1, 1) for m in (mpf(1)/2, 4, 40, 400)]
    b = sorted(x for x in b if -1 <= x <= 1); cuts = [b[0]]
    for x in b[1:]:
        if x - cuts[-1] > mpf(10)**-22: cuts.append(x)
    w = lambda s: sqrt(k*k + (1 - k*k)*s*s)
    out = [mpf(0)]*5; err = mpf(0)
    for lo, hi in zip(cuts, cuts[1:]):
        if not arcs(planes, (lo+hi)/2): continue
        for i in range(2, 5) if False else range(5):
            def f(s):
                A = arcs(planes, s); L = sum(q - p for p, q in A)
                if i == 0: return w(s)*L
                if i == 1: return L
                rho = sqrt(1 - s*s)
                if i == 2: return rho*sum(sin(q) - sin(p) for p, q in A)
                if i == 3: return rho*sum(cos(p) - cos(q) for p, q in A)
                return s*L
            v, e = quad(f, [lo, hi], error=True, maxdegree=7); out[i] += v; err = max(err, e)
    return out, err

def main():
    seed, count, family = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
    R = random.Random(seed*1000 + sum(map(ord, family))); done = 0
    def rnd():
        while True:
            v = tuple(mpf(R.gauss(0, 1)) for _ in range(3))
            if dot(v, v) > 0.01: return unit(v)
    while done < count:
        k = mpf(R.choice([1.0, 1.0001, 1.5, 0.5, 3.0, 0.3, 10.0, 0.1, 30.0, 0.03, 100.0, 0.01]))
        if family == "caps": planes = [(rnd(), mpf(R.uniform(-.98, .98)))]
        elif family == "poly": planes = [(rnd(), mpf(R.uniform(-.7, .6))) for _ in range(R.choice([2, 3, 4]))]
        elif family == "iso":
            planes = []
            for _ in range(R.choice([2, 3, 4, 5])):
                if R.random() < .55:
                    planes.append((mul(Z, R.choice([-1, 1])), mpf(R.uniform(-.9, .6))))
                else:
                    u = mpf(R.uniform(-3, 3)); planes.append(((cos(u), sin(u), mpf(0)), mpf(0)))
        elif family == "mixed":
            planes = [(rnd(), mpf(R.uniform(-.7, .5)))]
            for _ in range(R.choice([1, 2, 3])):
                if R.random() < .5: planes.append((mul(Z, R.choice([-1, 1])), mpf(R.uniform(-.9, .5))))
                else:
                    u = mpf(R.uniform(-3, 3)); planes.append(((cos(u), sin(u), mpf(0)), mpf(0)))
        elif family == "small":
            c = rnd() if R.random() < .5 else unit((mpf(R.gauss(0, .02)), mpf(R.gauss(0, .02)), mpf(1)))
            h = mpf(10)**mpf(R.uniform(-5, -1)); planes = [(c, sqrt(1 - h*h))]
        elif family == "nearly": # all of the spheroid but a small cap
            h = mpf(10)**mpf(R.uniform(-4, -1)); planes = [(rnd(), -sqrt(1 - h*h))]
        elif family == "holes": # the outside of disjoint caps
            planes = []
            for _ in range(60):
                n, a = rnd(), mpf(R.uniform(.05, .8))
                if all(acos(dot(n, mul(m, -1))) > a + acos(-g) + .02 for m, g in planes): planes.append((mul(n, -1), -cos(a)))
                if len(planes) == 4: break
        elif family == "pole": # through a pole, near one, and about one
            t = mpf(R.uniform(.05, 1.5)); u = mpf(R.uniform(-3, 3)); n = (sin(t)*cos(u), sin(t)*sin(u), cos(t))
            planes = [(n, cos(t) + mpf(R.choice([0, 0, 1e-12, -1e-12, 1e-8, -1e-8, 1e-5, -1e-5, 1e-3, -1e-3])))]
        try: loops = loops_of(planes)
        except AssertionError: continue
        if not loops or len(set(e[0] for lp in loops for e in lp)) < len(planes): continue
        if min(e[2]-e[1] for lp in loops for e in lp) < (1e-7 if family == "small" else 1e-3): continue
        (area, sph, x, y, z), err = integrals(planes, loops, k)
        n = (sph + turning(planes, loops))/(2*pi)
        comps = (n + len(loops))/2
        if abs(comps - 1) > mpf(10)**-12: continue
        a = mpf(R.choice([1.0, 1.0, 0.2, 7.0])); far = R.random() < .3
        o = tuple(mpf(R.choice([-1, 1])*R.uniform(20, 60)) if far else mpf(0) for _ in range(3))
        q = rnd(); u, v = basis(q); F = lambda p: add(mul(u, p[0]), mul(v, p[1]), mul(q, p[2]))
        S = lambda p: F((a*p[0], a*p[1], a*k*p[2]))
        va = F((a*a*k*x, a*a*k*y, a*a*z)); flux = a**3*k*sph + dot(o, va)
        g = lambda t: " ".join(repr(float(c)) for c in t)
        print(f"case {family}-{seed}-{done} {float(k)!r} {float(a)!r} {float(err):.1e}")
        print("frame", g(o), g(q), g(u))
        print("want", repr(float(a*a*area)), repr(float(flux)), repr(float(a*a*sph)))
        held = [s for s in (-1, 1) if all(n_[2]*s > d_ for n_, d_ in planes)]
        for s in held: print("held", g(add(o, S((0, 0, s)))))
        for lp in loops:
            print("loop")
            for i, t0, t1, *_ in lp:
                n_, d_ = planes[i]; e, f = basis(n_); r = sqrt(1 - d_*d_)
                print("edge", g(add(o, S(mul(n_, d_)))), g(S(mul(e, r))), g(S(mul(f, r))), g((t0, t1)))
        print("end", flush=True); done += 1
if __name__ == "__main__": main()
