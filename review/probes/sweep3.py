from oracle import *
mp.mp.dps=30
print("worst over latitude of bound/true at depth d inside (unit least radius)")
for (a,c) in [(1,100),(100,1),(1,10),(10,1),(1,30),(30,1)]:
    for d0 in [1.5e-9,1e-8,1.5e-6,1e-5,1e-4,1e-3]:
        worst=(9,None)
        for k in range(0,241):
            v=math.pi/2*k/240
            for vv in (v, ):
                px, py = a*math.cos(vv), c*math.sin(vv)
                nx, ny = c*math.cos(vv), a*math.sin(vv); nn=math.hypot(nx,ny); nx/=nn; ny/=nn
                x,y=px-d0*nx, py-d0*ny
                if x<0 or y<0: continue
                d=dist(a,c,x,y); b,_=off(a,c,x,y)
                q=float(b/d)
                if q<worst[0]: worst=(q,round(vv,4))
        print((a,c),d0,'min ratio %.4f at v=%s'%worst)
