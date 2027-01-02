import math, random
def n3(l, u): return (math.sin(l)*math.cos(u), math.sin(l)*math.sin(u), math.cos(l))
def dot(a, b): return sum(x*y for x, y in zip(a, b))
def cross(a, b): return (a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0])
H = math.pi/2

def valid(loops, pl, clear):
    """Every corner and every point along every edge is within all the other planes by `clear`."""
    b = 0
    for nn in loops:
        for i in range(nn):
            n, d = pl[b+i]
            lev = (-math.sin(n[3]), math.cos(n[3]), 0.0); nn3 = n[:3]
            up = cross(nn3, lev); r = math.sqrt(max(0, 1-d*d))
            if r == 0: return False
            if nn == 1: t0, t1 = 0, 2*math.pi
            else:
                def cor(p, q):
                    (m, dp), (k, dq) = pl[b+p % nn], pl[b+q % nn]
                    c = dot(m[:3], k[:3]); less = 1-c*c
                    if less < 1e-14: return None
                    f = [(dp-dq*c)/less*x+(dq-dp*c)/less*y for x, y in zip(m, k)]
                    s = (1-dot(f, f))/less
                    if s <= 1e-6: return None
                    return [x+y*math.sqrt(s) for x, y in zip(f, cross(m[:3], k[:3]))]
                x, y = cor(i-1, i), cor(i, i+1)
                if x is None or y is None: return False
                t0, t1 = math.atan2(dot(x, up), dot(x, lev)), math.atan2(dot(y, up), dot(y, lev))
                if t1 < t0: t1 += 2*math.pi
                if (t1-t0)*r < clear: return False
            for j in range(41):
                t = t0+(t1-t0)*j/40
                y = [d*a+r*(math.cos(t)*e+math.sin(t)*f) for a, e, f in zip(nn3, lev, up)]
                for q, (m, dq) in enumerate(pl):
                    if q == b+i: continue
                    near = nn > 1 and b <= q < b+nn and (q == b+(i-1) % nn and j == 0 or q == b+(i+1) % nn and j == 40)
                    if near: continue
                    if dot(m[:3], y)-dq <= (0 if nn > 1 and b <= q < b+nn else clear): return False
        b += nn
    return True

def plane(R):
    k = R.random()
    if k < .2: return [R.choice([0.0, math.pi]), R.uniform(-3, 3), R.uniform(-.95, .95)]
    if k < .5: return [H, R.uniform(-3.1, 3.1), 0.0]
    if k < .6: return [H+R.choice([-1, 1])*10**R.uniform(-7, -2), R.uniform(-3.1, 3.1), 10**R.uniform(-7, -2)]
    if k < .7:                       # through a pole, or beside it
        l = R.uniform(.05, 3.05); return [l, R.uniform(-3.1, 3.1), R.choice([-1, 1])*math.cos(l)+R.choice([0, 1e-3, -1e-3, 1e-6])]
    return [R.uniform(.02, 3.12), R.uniform(-3.1, 3.1), R.uniform(-.95, .95)]

def around(R, pl):
    """Each plane turned to hold one point, and all in their order round it."""
    z = R.uniform(-1, 1); u = R.uniform(-3, 3); r = math.sqrt(1-z*z); y = (r*math.cos(u), r*math.sin(u), z)
    e = (-math.sin(u), math.cos(u), 0.0); f = cross(y, e); out = []
    for l, a, d in pl:
        if dot(n3(l, a), y) < d:
            l, a, d = (math.pi-l if l != H else H), (a+math.pi if a < 0 else a-math.pi), -d
        n = n3(l, a); out.append((math.atan2(-dot(n, f), -dot(n, e)), [l, a, d]))
    return [p for _, p in sorted(out, key=lambda x: x[0])]

RATIOS = [.01, .03, .1, .5, .9, 1.0, 1.0001, 1.5, 5, 10, 40, 100]
def told(pl): return [(n3(p[0], p[1])+(p[1],), p[2]) for p in pl]

def outline(R, nn):
    """One loop of `nn` edges: planes that bound nothing are taken out one by one."""
    while True:
        pl = around(R, [plane(R) for _ in range(nn+R.choice([0, 1]))]) if nn > 1 else [plane(R)]
        while len(pl) >= nn:
            if any(abs(p[2]) > .9999 for p in pl): break
            if len(pl) == nn:
                if valid([nn], told(pl), 1e-2): return pl
                break
            fine = [pl[:i]+pl[i+1:] for i in range(len(pl))]
            fine = [p for p in fine if valid([nn], told(p), 1e-2)]
            if not fine: break
            pl = R.choice(fine)

def draw(R, far=False, kmax=5, ratio=None, first=None):
    nn, holes = R.choice([1, 2, 2, 3, 3, 3, 4, 4, kmax]), R.choice([0, 0, 0, 1, 2])
    while True:
        pl = first(R) if first else outline(R, nn); loops = [len(pl)]
        for _ in range(holes*60):
            rho = R.uniform(.02, .5)
            p = [R.uniform(.02, 3.1), R.uniform(-3.1, 3.1), -math.cos(rho)]
            if valid(loops+[1], told(pl+[p]), 1e-2): pl.append(p); loops.append(1)
            if len(loops) == holes+1: break
        k = ratio or R.choice(RATIOS)
        a = R.choice([1.0, 1.3, .2, 30.0])
        sc = R.choice([0, 3, 3, 1000]) if far else R.choice([0, 3])
        c = [sc*R.uniform(-1, 1) for _ in range(3)]
        fr = [R.choice([0.0, R.uniform(0, 3)]), R.choice([0.0, R.uniform(-3, 3)])]
        P = [a, k, *c, *fr, 0.0] + [x for p in pl for x in p]
        kinds = ''.join('p' if p[0] in (0.0, math.pi) else 'm' if p[0] == H and p[2] == 0 else 'a' for p in pl)
        return dict(name=f"{kinds}:{loops}:k{k}", loops=loops, P=P)

def line(i, c, R, width=0.0, plain=False):
    N = len(c['P'])
    dirv = [R.uniform(-1, 1) for _ in range(N)]
    against, rev, split = (0, 0, 1) if plain else (R.choice([0, 0, 1]), R.getrandbits(8), R.choice([1, 1, 2, 3]))
    c.update(against=against, rev=rev, split=split, dir=dirv, width=width, id=str(i))
    return ' '.join([str(i), str(against), str(rev), str(split), str(len(c['loops'])), *map(str, c['loops']),
                     *map(repr, c['P']), *map(repr, dirv), repr(width)])
