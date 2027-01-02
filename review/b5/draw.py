import random, math, json, sys
seed, count, mode, out = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3], sys.argv[4]
R = random.Random(seed)
H = math.pi/2
def nrm(p): l, u, d = p; return (math.sin(l)*math.cos(u), math.sin(l)*math.sin(u), math.cos(l))
dot = lambda a, b: sum(x*y for x, y in zip(a, b))
cross = lambda a, b: (a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0])
def unit(v): n = math.sqrt(dot(v, v)); return tuple(x/n for x in v)
def corner(P, Q):
    m, q, d, e = nrm(P), nrm(Q), P[2], Q[2]; t = dot(m, q); less = 1-t*t
    f = [(d-e*t)/less*x+(e-d*t)/less*y for x, y in zip(m, q)]
    return tuple(x+math.sqrt((1-dot(f, f))/less)*y for x, y in zip(f, cross(m, q)))
def pts(pl, n=24):
    """points along the loop"""
    o = []
    for i, P in enumerate(pl):
        m = nrm(P); l = (-math.sin(P[1]), math.cos(P[1]), 0); u = cross(m, l); r = math.sqrt(1-P[2]**2)
        t = lambda v: math.atan2(dot(v, u), dot(v, l))
        if len(pl) == 1: a, b = 0, 2*math.pi
        else:
            a, b = t(corner(pl[i-1], P)), t(corner(P, pl[(i+1) % len(pl)]))
            if b < a: b += 2*math.pi
            if b-a < 1e-6: raise ValueError
        for j in range(n+1):
            x = a+(b-a)*j/n; o.append((i, tuple(m[q]*P[2]+r*(l[q]*math.cos(x)+u[q]*math.sin(x)) for q in range(3))))
    return o
def valid(pl, slack=1e-9):
    for i, p in pts(pl):
        for j, P in enumerate(pl):
            if dot(p, nrm(P))-P[2] < -slack: return False
    # two edges that do not neighbour stay apart
    q = pts(pl); n = len(pl)
    for i, a in q:
        for j, b in q:
            if (i-j) % n not in (0, 1, n-1) and math.dist(a, b) < .02: return False
    return True
def polar(v): return math.acos(max(-1, min(1, v[2]))), math.atan2(v[1], v[0])
def poly():
    while True:
        c = unit([R.gauss(0, 1) for _ in range(3)])
        e1 = unit(cross(c, (.3, .5, .81))); e2 = cross(c, e1); n = R.choice([3, 3, 4, 5]); rad = R.choice([.1, .4, .8, 1.2])
        an = sorted(R.uniform(0, 2*math.pi) for _ in range(n))
        if any((an[(i+1) % n]-an[i]) % (2*math.pi) < .5 for i in range(n)): continue
        V = [unit([math.cos(rad)*x+math.sin(rad)*(math.cos(t)*y+math.sin(t)*z) for x, y, z in zip(c, e1, e2)]) for t in an]
        pl = []
        for i in range(n):
            a, b = V[i], V[(i+1) % n]; g = unit(cross(a, b)); ch = unit([a[j]+b[j] for j in range(3)])
            t = R.uniform(-.5, .5); m = unit([math.cos(t)*x+math.sin(t)*y for x, y in zip(g, ch)])
            l, u = polar(m); pl.append((l, u, dot(m, a)))
        try:
            if valid(pl): return pl
        except (ValueError, ZeroDivisionError): pass
def rect():
    s = sorted(R.uniform(-.95, .95) for _ in range(2))
    if s[1]-s[0] < .05: return rect()
    u = R.uniform(-3, 3); w = R.choice([.3, 1.1, 2.5])
    return [(0., .4, s[0]), (H, u+w-H, 0.), (math.pi, .4, -s[1]), (H, u+H, 0.)]
def sector():
    u, w, s = R.uniform(-3, 3), R.uniform(.3, 2.9), R.uniform(-.8, .9)
    return [(0., .4, s), (H, u+w-H, 0.), (H, u+H, 0.)]
def ssector():
    u, w, s = R.uniform(-3, 3), R.uniform(.3, 2.9), R.uniform(-.8, .9)
    return [(math.pi, .4, -s), (H, u+H, 0.), (H, u+w-H, 0.)]
def capa(lo=-.6, hi=.9): return [(R.uniform(.05, math.pi-.05), R.uniform(-3, 3), R.uniform(lo, hi))]
def capp(): return [(R.choice([0., math.pi]), .4, R.uniform(-.8, .9))]
def tri():
    u, w = R.uniform(-3, 3), R.uniform(.5, 2)
    return [(R.uniform(.2, .9), u+w/2+R.uniform(-.3, .3), R.uniform(0, .5)), (H, u+w-H, 0.), (H, u+H, 0.)]
def lens(): return [(R.uniform(.2, .6), 1., R.uniform(.5, .7)), (H, R.uniform(-.8, -.4)+0., 0.)]
def lune():
    u, w = R.uniform(-3, 3), R.uniform(.3, 2.9); return [(H, u+w-H, 0.), (H, u+H, 0.)]
def polecap():
    l = R.uniform(.3, 1.2); return [(l, R.uniform(-3, 3), math.cos(l)+R.choice([1e-3, -1e-3, .01]))]
def small(c, rad):
    """a small loop about the point c"""
    l, u = polar(c); return [(l, u, math.cos(rad))]
def holes(pl):
    # a point well inside
    for _ in range(200):
        c = unit([R.gauss(0, 1) for _ in range(3)])
        if all(dot(c, nrm(P))-P[2] > .25 for P in pl) and all(math.dist(c, p) > .3 for _, p in pts(pl)):
            return [[1, small(c, R.uniform(.05, .2))]]
    return []
KIN = dict(poly=poly, rect=rect, sector=sector, ssector=ssector, capa=capa, capp=capp, tri=tri, lens=lens, lune=lune, polecap=polecap)
W = ['poly']*4+['rect']*3+['sector', 'ssector', 'capa', 'capp', 'tri', 'tri', 'lens', 'lune', 'polecap', 'zone', 'zone', 'holes']
F = open(out+'.txt', 'w'); J = open(out+'.json', 'w'); i = 0
while i < count:
    kind = R.choice(W)
    try:
        if kind == 'zone':
            a, b = sorted((R.uniform(-.9, .9), R.uniform(-.9, .9)))
            if b-a < .1: continue
            loops = [[0, [(0., .4, a)]], [1, [(0., .4, b)] if R.random() < .5 else [(R.uniform(0, .1), .3, max(b, a+.3) if max(b, a+.3) < .95 else .9)]]]
            if not all(p[2] > a+.02 for _, p in pts(loops[1][1])): continue
        elif kind == 'holes':
            l = capa(-.6, .2); loops = [[0, l]]+holes(l)
            if len(loops) < 2: continue
        else:
            l = KIN[kind]()
            if not valid(l): continue
            loops = [[0, l]]
            if R.random() < .25: loops += holes(l)
    except (ValueError, ZeroDivisionError): continue
    k = 10**R.uniform(-2, 2) if mode != 'band' else 10**R.uniform(-1, 1)
    if R.random() < .1: k = 1.
    k = float(f'{k:.6g}'); a = 10**R.uniform(-.5, .5)
    eps = 1e-9
    place = R.choice([0, 1, 10])
    head = [a, k, *[R.uniform(-1, 1)*place for _ in range(3)], R.uniform(0, 3) if R.random() < .7 else 0., R.uniform(-3, 3)]
    ag = R.random() < .4
    LL = []
    for h, pl in loops:
        P = []
        for l, u, d in pl:
            off = [0., 0., 0.]; rnd = l in (0., math.pi)
            if mode in ('band', 'plane', 'wide'):
                q = R.random(); f = R.uniform(-.3, .3) if mode != 'wide' else R.uniform(-1.2, 1.2)*eps/a*min(1, k)*min(1, 1/k)
                if (q < .35 or mode == 'plane' and q < .5) and l == H: d += f
                elif (q < .6 or mode == 'plane' and q < .9) and l == H: l += f
                elif q < .9 and mode != 'plane': off[R.choice([0, 1, 2]) if not rnd else 2] = f*a
            if mode == 'lean' and l == H and R.random() < .6: l += R.choice([1, -1])*10**R.uniform(-7, -1); 
            P.append(dict(n=[l, u, d], round=rnd, split=R.choice([1, 1, 1, 2, 3]), back=R.random() < .4, off=off))
        LL.append([h, P])
    if mode == 'lean':
        try:
            if not all(valid([tuple(p['n']) for p in P]) for _, P in LL): continue
        except (ValueError, ZeroDivisionError): continue
    F.write(' '.join(map(repr, [i, eps, *head, int(ag), len(LL)])))
    for h, P in LL:
        F.write(f' {h} {len(P)}')
        for p in P: F.write(' '+' '.join(map(repr, [*p['n'], int(p['round']), p['split'], int(p['back']), *p['off']])))
    F.write('\n'); J.write(json.dumps(dict(id=i, kind=kind, head=head, against=ag, loops=LL, offs=mode in ('band', 'wide')))+'\n'); i += 1
