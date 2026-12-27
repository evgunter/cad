from orc import *
mp.mp.dps=30
# worst truth/bound over latitude for a point d inside along the normal, eps-scaled
for eps in (1e-6,1e-9):
  for M in (100,1,.1,.01):
    for r in (3,10,30,100):
      for pro in (0,1):
        a,c=(M/r,M) if pro else (M,M/r)
        if min(a,c)<20*eps: continue
        out=[]
        for k in (2,10,20):
            d=f(k)*eps; best=(0,0)
            for i in range(121):
                u=f(10)**(-4+4*f(i)/120)*mp.pi/2
                t=mp.pi/2-u if pro else u
                nr=mp.cos(t)/a; nz=mp.sin(t)/c; n=mp.sqrt(nr**2+nz**2)
                T=truth(a,c,a*mp.cos(t)-d*nr/n,c*mp.sin(t)-d*nz/n)
                B=bound(a,c,a*mp.cos(t)-d*nr/n,c*mp.sin(t)-d*nz/n)
                q=B/eps
                rr=T/B
                if rr>best[0]: best=(rr,float(t),float(T/eps),float(q))
            out.append("k=%d: x%.2f (lat %.3f, true %.2f eps, read %.2f eps)"%(k,best[0],best[1],best[2],best[3]))
        print("eps",eps,"radii",(a,c),"; ".join(out))
