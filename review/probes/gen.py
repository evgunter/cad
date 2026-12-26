from oracle import *
mp.mp.dps = 50
random.seed(11)
out = open('off_spheroid_points.txt','w')
boxes = open('off_spheroid_boxes.txt','w')
def emit(a,c,x,y):
    d = dist(a,c,x,y)
    lo = math.nextafter(float(d), -math.inf) if d > 0 else 0.0
    ins = 1 if inside(a,c,x,y) else 0
    out.write("%r %r %r %r %r %d\n" % (float(a),float(c),float(x),float(y),lo,ins))
shapes = [(1,100),(100,1),(1,10),(10,1),(1,1.0000001),(1.0000001,1),(1,3),(3,1),(1,30),(30,1)]
n=0
for (a0,c0) in shapes:
  for size in [1e-3, 1.0, 1e3]:
    a, c = a0*size, c0*size
    m, M = min(a,c), max(a,c); R = m*m/M
    for v in [0, 1e-6, 1e-3, 0.01, 0.1, 0.3, 0.7, 1.0, 1.3, 1.5, 1.57, math.pi/2-1e-4, math.pi/2-1e-7, math.pi/2]:
        px, py = a*math.cos(v), c*math.sin(v)
        nx, ny = c*math.cos(v), a*math.sin(v)
        nn = math.hypot(nx, ny); nx/=nn; ny/=nn
        for d in [0, 1e-12*m, 1e-9*m, 1e-6*m, 1e-3*R, 0.01*R, 0.1*R, 0.5*R, R, 2*R, 0.1*m, 0.5*m, m, 5*M]:
            for s in (1,-1):
                x, y = px+s*d*nx, py+s*d*ny
                if x < 0 or y < 0: continue
                emit(a,c,x,y); n+=1
    for t in [0, 1e-9, 1e-3, 0.1, 0.5, 0.9, 0.99, 0.9999, 1.0, 1.0001, 1.5, 5]:
        emit(a,c,0,t*c); emit(a,c,t*a,0); emit(a,c,1e-12*a,t*c); emit(a,c,t*a,1e-12*c); n+=4
    for _ in range(30):
        emit(a,c,random.uniform(0,1.5)*a, random.uniform(0,1.5)*c); n+=1
    # boxes: (centre, half widths); min true distance over a 9x9 grid of the box
    for _ in range(25):
        cx, cy = random.uniform(0,1.4)*a, random.uniform(0,1.4)*c
        if random.random()<0.3: cx = 0.0
        if random.random()<0.3: cy = 0.0
        wx = random.choice([1e-9,1e-4,1e-2,0.2])*m; wy = random.choice([1e-9,1e-4,1e-2,0.2])*m
        x0,x1 = max(cx-wx,0.0), cx+wx; y0,y1 = cy-wy, cy+wy
        least = None
        for i in range(9):
            for j in range(9):
                x = x0+(x1-x0)*i/8; y = y0+(y1-y0)*j/8
                d = dist(a,c,x,y)
                least = d if least is None else min(least,d)
        lo = float(least)
        boxes.write("%r %r %r %r %r %r %r\n" % (float(a),float(c),x0,x1,y0,y1,lo))
print(n)
