# focused: flat discs/strips with a wall leaving the rim (cone, sphere, torus, cylinder), rims crossing; lips that come back near, to, or past the plane
import p3
from p3 import *
from p5 import mk,okb
def bod(rng,side):
    s=Bod.__new__(Bod); s.rv=rng.random()<.7; s.side=side
    r0=rng.choice([.6,.8,1.]); pts=[(0,0),(r0,0)] if s.rv or rng.random()<.5 else [(-2,.3),(-r0,0),(r0,0)]
    d=rng.choice([.5,.2,.1,.05,.01,1e-3]); r1=r0+rng.choice([.05,.2,.4]); pts.append((r1,d))
    lip=rng.random()
    if lip<.6:
        r2=r1+rng.choice([.1,.3]); e=rng.choice([.3,.1,.01,30*EPS,.3*EPS,0,0,-.3*EPS,-30*EPS,-.01,-.1]); pts.append((r2,e))
        if rng.random()<.3: pts.append((r2+.2,rng.choice([.1,e,.3])))
    bs=[]
    for p,q in zip(pts,pts[1:]):
        fl=abs(math.atan2(q[1]-p[1],q[0]-p[0])); lv=p[1]==q[1]
        c=[0] if lv else [0,.1,-.1,.25,-.25,math.tan(fl/2),-math.tan(fl/2)]
        b=rng.choice(c); bs.append(b if okb(p,q,b) else 0)
    s.pr=mk([(x,side*z) for x,z in pts],[b*(1 if side>0 else -1) for b in bs],side,s.rv); s.w=rng.choice([1,1.5])
    s.c=(0,0) if side<0 else rng.choice([(.3,0),(.5,.25),(.9,.1),(.05,0),(0,0)]); s.t=0 if side<0 or s.rv else rng.choice([0,.5,math.pi/2,2.5])
    return s
def g9(rng): return bod(rng,-1),bod(rng,1),rng.choice([0]*8+[-30*EPS,-.6*EPS,.6*EPS]),rng.random()<.3
if __name__=="__main__": run(g9,9)
