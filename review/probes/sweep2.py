from oracle import *
print("ratio bound/true, by depth/R (R = m^2/M), inside(-) and outside(+)")
for (a,c) in [(1,100),(100,1),(1,10),(10,1)]:
    m,M=min(a,c),max(a,c); R=m*m/M
    for v,name in [(0,'equator'),(0.7,'mid'),(math.pi/2,'pole'),(math.pi/2-0.01,'by pole'),(0.01,'by equator')]:
        px, py = a*math.cos(v), c*math.sin(v)
        nx, ny = c*math.cos(v), a*math.sin(v); nn=math.hypot(nx,ny); nx/=nn; ny/=nn
        row=[]
        for k in [1e-4,1e-2,0.1,0.5,1,2]:
            for s in (-1,1):
                d0=k*R; x,y=px+s*d0*nx, py+s*d0*ny
                if x<0: row.append('  -  '); continue
                d=dist(a,c,x,y); b,_=off(a,c,x,y)
                row.append('%+.0e:%.3f'%(s*k, float(max(b,0)/d)))
        print((a,c),name,' '.join(row))
# residual claims
print("residual: outside res/δ in [1/3,1]; inside |res|/δ >= 1")
lo_out=9; hi_out=0; lo_in=9; worst=None
random.seed(3)
for (a,c) in [(1,100),(100,1),(1,10),(10,1),(1,2),(2,1)]:
    for _ in range(3000):
        x=random.uniform(0,3)*a*random.choice([1,1,0.01]); y=random.uniform(0,3)*c*random.choice([1,1,0.01])
        d=dist(a,c,x,y)
        if d==0: continue
        r=residual(a,c,x,y)
        if inside(a,c,x,y):
            q=float(-r/d); 
            if q<lo_in: lo_in=q; win=(a,c,x,y)
        else:
            q=float(r/d); 
            if q<lo_out: lo_out=q; wout=(a,c,x,y)
            hi_out=max(hi_out,q)
print("outside min", lo_out, wout, "max", hi_out, "inside min", lo_in, win)
