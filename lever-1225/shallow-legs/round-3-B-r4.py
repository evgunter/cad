import random,math
from sim import *
def sc_i(th):
    f=lane('i'); a,b=f.sc(th.l),f.sc(th.h)
    return [I(min(q.l,r.l),max(q.h,r.h)) for q,r in zip(a,b)]
# prog: start, list of (angle increment or bearing, len), rel flag; last heading toward(1,1/fall); to height
def chain(kind,x0,y0,legs,rel,fall,lev,posed):
    f=lane(kind); N=f.num; dx=dy=N(0.0); th=N(0.0)
    if not posed: dx,dy=N(x0),N(y0)
    for a,l in legs:
        th=th+N(a) if rel else N(a)
        s,c=sc_i(th) if kind=='i' else f.sc(th)
        dx=dx+c*N(l); dy=dy+s*N(l)
    a,b=N(float(fall)),N(1.0); n=f.sqrt(a*a+b*b); r=b/n; q=a/n
    gap=(N(lev)-N(y0))-dy if posed else N(lev)-dy
    x=dx+q*(gap/r)
    return x+N(x0) if posed else x
def rows(name,mk,fall):
    for posed in(0,1):
        E=[];W=[]
        for sd in range(60):
            x0,y0,legs,rel=mk(random.Random(sd)); 
            t=chain('d',x0,y0,legs,rel,fall,0.0,1); 
            # level: 60 m run to mm-ish
            dy=D(0);th=D(0)
            for a,l in legs:
                th=th+D(a) if rel else D(a); dy+=dsincos(th)[0]*D(l)
            lev=round(float(D(y0)+dy)+60/fall,3); 
            if lev<=float(D(y0)+dy): lev+=.001
            d=chain('d',x0,y0,legs,rel,fall,lev,1); fl=chain('f',x0,y0,legs,rel,fall,lev,posed); i=chain('i',x0,y0,legs,rel,fall,lev,posed)
            E.append(abs(float(D(fl)-d))/1e-9); W.append(max(i.h-fl,fl-i.l)/1e-9)
        E.sort();W.sort(); print(f"{name:44s} 1:{fall:<6} {'from last written' if posed else 'from origin      '} err {E[30]:.2g}/{E[-1]:.2g}  encl {W[30]:.2g}/{W[-1]:.2g}  refused {sum(w>9 for w in W)}/60")
def canal(r): return 0.0,600.0,[(1e-4+r.uniform(-2e-5,2e-5),round(r.uniform(80,120),3)) for _ in range(8)],0
def defl(S,y0): 
    def m(r):
        L=[(math.radians(round(r.uniform(5,40),4)),round(S*r.uniform(.6,1.4),3))]
        return 100.0,y0,L+[(math.radians(round(r.uniform(-30,30),4)),round(S*r.uniform(.6,1.4),3)) for _ in range(19)],1
    return m
def bear(S,y0):
    return lambda r:(100.0,y0,[(math.radians(round(r.uniform(-20,60),4)),round(S*r.uniform(.6,1.4),3)) for _ in range(20)],0)
rows("canal 8 reaches ~100 m at 600",canal,5000); rows("canal 8 reaches ~100 m at 600",canal,10000)
for S in(5,25,50,100):
    for y0 in(0.0,500.0):
        if S in(5,25) or y0==0: 
            rows(f"20 deflections ~{S} m, start y={y0:g}",defl(S,y0),5000)
rows("20 bearings ~100 m, start y=0",bear(100,0.0),5000); rows("20 bearings ~100 m, start y=0",bear(100,0.0),10000)
rows("20 bearings ~50 m, start y=0",bear(50,0.0),10000)
def spike(r):
    up=900*r.uniform(.8,1); return 0.0,0.0,[(math.atan2(.8,.6),up),(math.atan2(-1,.3),round(up*.8*math.sqrt(1.09),3))],0
rows("spike back by lengths",spike,1000000); rows("spike back by lengths",spike,5000)
# held frame whose rounding came from 600 m, wall at y=1
u=1.1368683772161603e-13
for s in(1e-5,1e-6): print("wall at y=1, frame off 1 ulp(600), slope",s,"off",u/s/1e-9,"eps; lever/R",1/s/2533274.79,"; enclosure pad ~",2*2**-52/s/1e-9,"eps")
