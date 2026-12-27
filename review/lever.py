"""Faces with one small-radius edge tilted about its own centre so that no point of it leaves the
spheroid by more than AMP (3e-10, under a third of the band)."""
from lib import *
import sys
AMP=mpf(float(sys.argv[1])) if len(sys.argv)>1 else mpf('3e-10')
def tilt(which):
    def f(pl,c,p,q):
        n=cross(unit(p),unit(q)); 
        return (c,add(p,mul(n,AMP)),q) if which=='p' else (c,p,add(q,mul(n,AMP)))
    return f
i=0
for kap in (1.0,1.5,0.7,3.0,10.0,0.1):
    pl=Place(1.0,kap)
    for rho in (0.3,0.1,0.03,0.01,3e-3,1e-3,1e-4):
        for w in 'pq':
            s=mp.sqrt(1-mpf(rho)**2); lo=mp.sqrt(1-mpf(2*rho)**2)
            # a rectangle by the pole: the upper parallel tilted
            c=[(0.3,lo),(1.3,lo),(1.3,s),(0.3,s)]; lp=chart(c); lp[2].pert=tilt(w)
            print(line('rect-%s:%d:1:%g:%g'%(w,i,kap,rho),pl,[lp],[])); i+=1
            # half of a small round piece about a point of the equator, off a great circle
            m=V(1,0,0); d=mp.sqrt(1-mpf(rho)**2); A,B=(d,mpf(0),mpf(-rho)),(d,mpf(0),mpf(rho))
            lp=[Arc(A,B,m),Arc(B,A,unit(cross(B,A)))]; lp[0].pert=tilt(w)
            print(line('half-%s:%d:1:%g:%g'%(w,i,kap,rho),pl,[lp],[])); i+=1
