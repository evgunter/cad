from oracle import *
random.seed(7)
worst_over = 0; rows = []
shapes = [(1,100),(100,1),(1,10),(10,1),(1,1.01),(1.01,1),(1,3),(3,1)]
bad = []
stats = {}
for (a0,c0) in shapes:
  for size in [1e-3, 1, 1e3]:
    a, c = a0*size, c0*size
    m, M = min(a,c), max(a,c)
    R = m*m/M
    pts = []
    # near surface: at latitudes, normal offsets of various magnitudes relative to R and m
    for v in [0, 1e-6, 1e-3, 0.01, 0.1, 0.3, 0.7, 1.0, 1.3, 1.5, 1.57, math.pi/2-1e-4, math.pi/2-1e-7, math.pi/2]:
        px, py = a*math.cos(v), c*math.sin(v)
        nx, ny = c*math.cos(v), a*math.sin(v)
        nn = math.hypot(nx, ny); nx/=nn; ny/=nn
        for d in [1e-9*m, 1e-6*m, 1e-3*R, 0.01*R, 0.1*R, 0.5*R, R, 2*R, 0.1*m, 0.5*m, m, 5*M]:
            for s in (1,-1):
                x, y = px+s*d*nx, py+s*d*ny
                if x < 0: continue
                pts.append((x,y,('lat',v,s*d)))
    # axis, inside evolute, centre
    for t in [0, 1e-9, 1e-3, 0.1, 0.5, 0.9, 0.99, 0.9999, 1.0, 1.0001, 1.5]:
        pts.append((0, t*c, ('axis',t)))
        pts.append((t*a, 0, ('equator',t)))
        pts.append((1e-12*a, t*c, ('nearaxis',t)))
    for _ in range(40):
        pts.append((random.uniform(0,1.5)*a, random.uniform(0,1.5)*c, 'rand'))
    for (x,y,tag) in pts:
        d = dist(a,c,x,y)
        b, parts = off(a,c,x,y)
        if b > d*(1+mp.mpf(10)**-30) + mp.mpf(10)**-40:
            bad.append((a,c,x,y,tag,float(b),float(d)))
        ins = inside(a,c,x,y)
        key = (a0,c0,size,ins)
        if d > 0:
            ratio = float(max(b,0)/d)
            st = stats.setdefault(key, [1.0, None])
            if ratio < st[0]: st[0] = ratio; st[1] = (tag, float(d), float(b))
print("violations:", len(bad))
for b in bad[:20]: print(b)
for k in sorted(stats): print(k, stats[k])
