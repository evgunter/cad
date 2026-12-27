"""A cap-like face whose side is two arcs, joined smoothly, of circles that all but agree; long and short arcs."""
from lib import *
import sys
rng=random.Random(5); src=open('joints.py').read().split('i=0\nwhile')[0].replace('int(sys.argv[1])','5').replace('int(sys.argv[2])','0'); exec(src)
i=0
while i<900:
    kap=rng.choice([0.01,0.1,1.0,1.5,10.0,100.0]); pl=Place(1.0,kap); c=rv(); T=unit(cross(c,rv())); R=mpf(rng.choice([rng.uniform(.3,1.5),math.pi/2-1e-4])); dl=mpf(10**rng.uniform(-10,-6))*rng.choice([1,-1])
    t1,t2=mpf(rng.uniform(.3,3.8)),mpf(rng.uniform(.3,3.8))
    if t1+t2>5.5: continue
    e1,B,T1=run(c,T,R,t1); e2,C,_=run(B,T1,R+dl,t2); 
    m=e1.m; lp=[e1,e2]
    # close it through a point beyond the open side, on the other side of the chord from the centre of the arcs' circle
    mid=run(C,_,R,(2*mp.pi-t1-t2)/2)[1]; lp+=[between(C,mid,mpf('0.05')),between(mid,c,mpf('0.05'))]
    held=[p for p in(NP,SP) if inside(lp,p)==1 and dot(p,m)>-0.2]
    print(line('kin:%d:1:%g:1:%.2g:%.3g:%.3g'%(i,kap,float(dl),float(t1),float(t2)),pl,[lp],held)); i+=1
