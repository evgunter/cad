"""Review probe: draws spheroid faces. usage: gen.py SEED COUNT MODE > file
MODE: exact | off | box | bigbox | small | flatcap. Every face is made in a unit sphere at 40
digits, stretched, turned and moved, and rounded to f64 once at the end."""
import sys, random, struct
from mpmath import mp, mpf, sqrt, sin, cos, atan2, pi, matrix
mp.dps = 40
seed, count, mode = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
lo, hi = (float(sys.argv[4]), float(sys.argv[5])) if len(sys.argv) > 5 else (-4, 4)
R = random.Random(seed)
def hx(x): return '%016x' % struct.unpack('>Q', struct.pack('>d', float(x)))[0]
add = lambda a, b: [x + y for x, y in zip(a, b)]
sub = lambda a, b: [x - y for x, y in zip(a, b)]
mul = lambda a, s: [x * s for x in a]
dot = lambda a, b: sum(x * y for x, y in zip(a, b))
cross = lambda a, b: [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
norm = lambda a: sqrt(dot(a, a))
unit = lambda a: mul(a, 1 / norm(a))
def rdir(): return unit([mpf(R.gauss(0, 1)) for _ in range(3)])
def basis(n):
    h = [1, 0, 0] if abs(n[0]) < .7 else [0, 1, 0]
    u = unit(cross(h, n)); return u, cross(n, u)

def sharp(kap):
    """a cap whose rim runs where the spheroid is sharply curved: by the equator of a flat one, by a pole of a slender one."""
    k = kap if kap < 1 else 1 / kap
    q = k * mpf(R.uniform(.2, 3))
    d, tilt = (q, k * mpf(R.choice([0, R.uniform(0, 1)]))) if kap < 1 else (sqrt(1 - q * q), q * mpf(R.choice([0, R.uniform(0, .8)])))
    l = mpf(R.uniform(0, 6)); n = [sin(tilt) * cos(l), sin(tilt) * sin(l), cos(tilt)]
    return 'sharp' + ('P' if tilt == 0 else 'A'), [[(n, d, None, None, tilt == 0, True)]]

def planes():
    """loops of (n, d, from, to, round): edge i runs about n from `from` to `to`, None for a whole turn."""
    kind = R.choice(['cap', 'parallel', 'poly', 'poly', 'poly', 'rect', 'hole', 'annulus', 'lune'])
    if mode == 'small': kind = 'poly'
    zup = [mpf(0), mpf(0), mpf(1)]
    g = rdir()
    rho = mpf(10) ** mpf(R.uniform(-1.3, 0)) if mode != 'small' else mpf(10) ** mpf(R.uniform(-3, -1.5))
    if kind in ('cap', 'annulus'):
        r = mpf(R.uniform(.1, 2.6))
        out = [[(g, cos(r), None, None, False, True)]]
        if kind == 'annulus': out.append([(unit(add(g, mul(rdir(), r * mpf(.1)))), cos(r * mpf(R.uniform(.3, .7))), None, None, False, False)])
        return kind, out
    if kind == 'parallel':
        d = mpf(R.uniform(-.95, .95))
        out = [[(zup, d, None, None, True, True)]]
        if R.random() < .4: out.append([(zup, d + (1 - d) * mpf(R.uniform(.2, .9)), None, None, True, False)])
        return kind, out
    def chain(vs, tilt):
        es = []
        for i, v in enumerate(vs):
            w = vs[(i + 1) % len(vs)]
            n = add(mul(unit(cross(v, w)), cos(tilt[i])), mul(unit(add(v, w)), sin(tilt[i])))
            es.append((n, dot(n, v), v, w, False, True))
        return es
    if kind in ('poly', 'hole'):
        m = R.randint(3, 5) if kind == 'poly' else R.randint(3, 4)
        u, v = basis(g); off = R.uniform(0, 6)
        rr = rho if kind == 'poly' else max(rho, mpf(.3))
        vs = []
        for i in range(m):
            t = mpf(off + 6.283185 * (i + R.uniform(-.2, .2)) / m); q = rr * mpf(R.uniform(.7, 1))
            vs.append(add(mul(g, cos(q)), mul(add(mul(u, cos(t)), mul(v, sin(t))), sin(q))))
        out = [chain(vs, [mpf(R.uniform(-.25, .25)) for _ in vs])]
        if kind == 'hole': out.append([(g, cos(rr * mpf(.2)), None, None, False, False)])
        return kind, out
    sph = lambda la, lo: [cos(la) * cos(lo), cos(la) * sin(lo), sin(la)]
    l0, wide = mpf(R.uniform(-3, 3)), mpf(R.uniform(.1, 2.8))
    if kind == 'rect':
        a = mpf(R.uniform(-1.4, 1.1)); b = a + mpf(R.uniform(.05, float(mpf(1.45) - a)))
        A, B, C, D = sph(a, l0), sph(a, l0 + wide), sph(b, l0 + wide), sph(b, l0)
        mer = lambda l: [sin(l), -cos(l), mpf(0)]
        return kind, [[(zup, sin(a), A, B, True, True), (mer(l0 + wide), mpf(0), B, C, False, True),
                      ([0, 0, mpf(-1)], -sin(b), C, D, True, True), (mul(mer(l0), -1), mpf(0), D, A, False, True)]]
    u, v = basis(g); h = mpf(R.uniform(.3, 1.2)); dd = mpf(R.uniform(-.3, .2))
    n1 = add(mul(u, cos(h)), mul(g, sin(h))); n2 = add(mul(u, -cos(h)), mul(g, sin(h)))
    dt = dot(n1, n2); f = mul(add(n1, n2), dd / (1 + dt)); q = mul(v, sqrt(1 - dot(f, f)))
    P, Q = add(f, q), sub(f, q)
    if dot(cross(n1, n2), v) < 0: P, Q = Q, P
    return kind, [[(n1, dd, Q, P, False, True), (n2, dd, P, Q, False, True)]]

def numbers(kap, a, C, K, loops, shift):
    """K: rotation columns (x,y,z). every number of the face, mp."""
    x = list(C) + list(K[2]) + list(K[0]) + [a, a * kap]
    place = lambda p: add(add(mul(K[0], p[0]), mul(K[1], p[1])), mul(K[2], p[2]))
    st = lambda p: [p[0] * a, p[1] * a, p[2] * a * kap]
    shape = []
    for lp in loops:
        row = []
        for (n, d, fr, to, rnd, fwd) in lp:
            n = unit(n); r = sqrt(1 - d * d); u, v = basis(n)
            ang = lambda p: atan2(dot(p, v), dot(p, u))
            t0, t1 = (mpf(0), 2 * pi) if fr is None else (ang(fr), ang(to))
            while t1 <= t0: t1 += 2 * pi
            P, Q = st(mul(u, r)), st(mul(v, r)); o = st(mul(n, d))
            if rnd or abs(kap - 1) == 0:
                e = [place(o), cross(unit(P), unit(Q)), unit(P), norm(P), norm(P), t0, t1]; ell = False; s = 0
                if fr is None: pass
            else:
                s = atan2(2 * dot(P, Q), dot(P, P) - dot(Q, Q)) / 2
                P, Q = add(mul(P, cos(s)), mul(Q, sin(s))), sub(mul(Q, cos(s)), mul(P, sin(s)))
                e = [place(o), cross(unit(P), unit(Q)), unit(P), norm(P), norm(Q), t0 - s, t1 - s]; ell = True
                if fr is None: e[5], e[6] = mpf(0), 2 * pi
            ax, uu = place(e[1]), place(e[2])
            sh = shift[len(shape)][len(row)]
            x += list(add(add(e[0], C), sh[0:3])) + list(add(ax, sh[3:6])) + list(uu) + [e[3] + sh[6], e[4] + sh[7] * (1 if ell else 0) + (0 if ell else sh[6]), e[5], e[6]]
            row.append(('E' if ell else 'C') + ('+' if fwd else '-'))
        shape.append(row)
    return shape, x

for case in range(count):
    kind, loops = planes()
    kap = mpf(float(10 ** R.uniform(lo, hi)))
    if R.random() < .06 and mode != 'sharp': kap = mpf(1)
    a = mpf(float(10 ** R.uniform(-.5, 1.2)))
    if mode == 'sharp': kind, loops = sharp(kap)
    if max(kap, 1) * a > 1e4: a = mpf(1)
    far = R.choice([0, 1, 1, 30, 1000])
    C = [mpf(float(far * R.gauss(0, 1))) for _ in range(3)]
    k = rdir() if R.random() < .8 else [mpf(0), mpf(0), mpf(1)]
    u, v = basis(k); K = [u, v, k]
    eps = mpf(1e-9)
    level = 0 if mode in ('exact', 'box0') else R.choice([1e-3, 1e-2, .1, .3])
    size = a * max(kap, 1)
    shift = []
    for lp in loops:
        row = []
        for _ in lp:
            s = mul(rdir(), eps * level * mpf(R.random()))
            tl = mul(rdir(), eps * level / size * mpf(R.choice([0, .3])))
            row.append(s + tl + [eps * level * mpf(R.uniform(-.3, .3)) * R.choice([0, 1]), eps * level * mpf(R.uniform(-.3, .3)) * R.choice([0, 1])])
        shift.append(row)
    shape, x = numbers(kap, a, C, K, loops, shift)
    n = len(x); E = (n - 11) // 13
    seeds = []
    pick = R.sample(range(11), 3) + [11 + R.randrange(13 * E) for _ in range(6)]
    for p in pick: seeds.append([1.0 if i == p else 0.0 for i in range(n)])
    # rigid: a shift, a scaling, a turn about a point
    s1, s2, s3 = [0.0] * n, [0.0] * n, [0.0] * n
    T, w = rdir(), rdir()
    pts = [0] + [11 + 13 * i for i in range(E)]; vecs = [3, 6] + [11 + 13 * i + o for i in range(E) for o in (3, 6)]
    for p in pts:
        for j in range(3): s1[p + j] = T[j]; s2[p + j] = x[p + j]; s3[p + j] = cross(w, x[p:p + 3])[j]
    for p in vecs:
        for j in range(3): s3[p + j] = cross(w, x[p:p + 3])[j]
    for p in [9, 10] + [11 + 13 * i + o for i in range(E) for o in (9, 10)]: s2[p] = x[p]
    seeds += [s1, s2, s3]
    # the face's own: the sections move as the spheroid's ratio does, and as one plane does
    h = mpf(10) ** -12
    up, dn = (numbers(kap * (1 + q), a, C, K, loops, shift)[1] for q in (h, -h))
    seeds.append([(p - q) / (2 * h * kap) for p, q in zip(up, dn)])
    li = R.randrange(len(loops)); 
    if all(e[2] is None for e in loops[li]):
        def moved(q):
            L = [list(l) for l in loops]; e = L[li][0]; L[li][0] = (e[0], e[1] + q) + e[2:]; return numbers(kap, a, C, K, L, shift)[1]
    else:
        def moved(q):  # every corner slides, each edge's plane through its two
            return numbers(kap, a * (1 + q), C, K, loops, shift)[1]
    seeds.append([(p - q) / (2 * h) for p, q in zip(moved(h), moved(-h))])
    seeds.append([R.gauss(0, 1) for _ in range(n)])
    seeds.append([R.gauss(0, 1) * R.choice([0, 0, 0, 1]) for _ in range(n)])
    wide = [0.0] * n
    if mode.startswith('box'):
        q = float(10 ** R.uniform(-13, -10.3))
        for i in range(n):
            if R.random() < .3: wide[i] = q * max(1.0, 1.0)
    sense = R.random() < .7
    order = None
    if not sense:  # the inner side: every loop run the other way
        order = list(range(11)); at = 11; flipped = []
        for r in shape:
            m = len(r)
            for i in reversed(range(m)): order += list(range(at + 13 * i, at + 13 * i + 13))
            flipped.append([e[0] + ('-' if e[1] == '+' else '+') for e in reversed(r)]); at += 13 * m
        shape = flipped; x = [x[i] for i in order]; wide = [wide[i] for i in order]; seeds = [[s[i] for i in order] for s in seeds]
    st = R.choice('01')
    if mode.startswith('v'):  # each edge's traversal start stated as its vertex's own point, off it by part of the band, with its own rate
        st = '2'; E = (n - 11) // 13; signs = [e[1] for r in shape for e in r]
        def put(v, f): return v[:11] + [y for i in range(E) for y in v[11 + 13 * i:24 + 13 * i] + f(i)]
        def start(i):
            e = x[11 + 13 * i:24 + 13 * i]; w, u = unit(e[3:6]), e[6:9]; u = unit(sub(u, mul(w, dot(u, w)))); v = cross(w, u)
            t = e[11] if signs[i] == '+' else e[12]
            return add(add(add(e[0:3], mul(u, e[9] * cos(t))), mul(v, e[10] * sin(t))), mul(rdir(), eps * mpf(R.choice([0, .2, .4]))))
        starts = [start(i) for i in range(E)]
        seeds = [put(s, lambda i: [0.0] * 3) for s in seeds[12:]] + [put([0.0] * n, lambda i: [R.gauss(0, 1) * R.choice([0, 1]) for _ in range(3)]) for _ in range(12)]
        x = put(x, lambda i: starts[i]); wide = put(wide, lambda i: [0.0] * 3)
    print('case', f'{mode}{seed}-{case}-{kind}-{mp.nstr(kap, 3)}-l{level}-f{far}', '1' if sense else '0', st, ' '.join(','.join(r) for r in shape))
    print('x', *map(hx, x)); print('w', *map(hx, wide))
    for s in seeds: print('s', *map(hx, s))
