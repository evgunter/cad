import math,random,sys; sys.path.insert(0,'.')
import sim
from sim import *
def trav(n,scale,fall,seed,rel=False):
    r=random.Random(seed); p=[('at',0.0,0.0)]
    for i in range(n):
        b=math.radians(round(r.uniform(5,60),2))
        if rel: p+=[('angle',b)] if i==0 else [('turn',math.radians(round(r.uniform(-40,40),2)))]
        else: p+=[('angle',b)]
        p+=[('line',round(scale*r.uniform(.5,1.5),3))]
    y=run(p,'f')[-1][1]
    lev=round(y+scale/fall,3+4)
    return p+[('toward',float(fall),1.0),('aty',lev)]
for rel in(0,1):
  for scale in(1,5,25,45):
    for fall in(200,5000):
        E=[];W=[]
        for sd in range(100):
            p=trav(20,scale,fall,sd,rel); 
            f=run(p,'f',True)[-1];d=run(p,'d',True)[-1];i=run(p,'i',True)[-1]
            E.append(abs(float(D(f[0])-d[0]))/1e-9); W.append(max(i[0].h-f[0],f[0]-i[0].l)/1e-9)
        E.sort();W.sort()
        print("turns" if rel else "bearings",f"20 legs ~{scale} m, 1:{fall}: err median {E[50]:.2g} worst {E[-1]:.2g} eps; enclosed median {W[50]:.2g} worst {W[-1]:.2g} eps; >9eps {sum(w>9 for w in W)}/100")
