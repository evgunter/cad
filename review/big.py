"""z2's n3: exact sections of large prolate spheroids, near the pole and not."""
from lib import *
i=0
for kap in (10.0,30.0,100.0):
    for a in (100.0,1000.0):
        pl=Place(a,kap)
        for t in (0.02,0.3,1.0,1.5,math.pi/2-1e-3):
            for d in (0.05,0.4,0.9,0.999,0.999999):
                lp,m=cap(mpf(t),mpf(0),mpf(d)); held=[p for p in(NP,SP) if dot(p,m)>d]
                print(line('big:%d:1:%g:%g:%g:%g'%(i,kap,a,t,d),pl,[lp],held)); i+=1
