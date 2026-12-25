# A circle that crosses an ellipse shallowly near P1 (a secant `depth` eps deep), and passes
# `gap` eps clear of it at P2, a third of a turn away. The faces' edges are near P1 only.
import math, sys, numpy as np
sys.path.insert(0, __import__('os').path.join(__import__('os').path.dirname(__file__), '..'))
import r2_10814_survey as R
EPS=1e-9
a,b=1.3,0.6
E=R.Conic((0,0),a,b,0.0)
def mins(c):
    f=lambda t: np.hypot(*(E.pt(t)-c))
    out=[]
    for t0 in (1.06,-1.06):
        t=t0;h=1e-3
        for _ in range(400):
            best=min((t-h,t,t+h),key=f)
            if best==t:
                h*=0.5
                if h<1e-17: break
            t=best
        out.append((t,f(t)))
    return out
lines=[];ks=[]
for depth in (15,20,30):
    for gap in (0.5,3,6,30,3000):
        lo,hi=-1e-5,1e-5
        want=(depth+gap)*EPS
        for _ in range(200):
            cy=0.5*(lo+hi)
            (t1,d1),(t2,d2)=mins(np.array([0.5,cy]))
            if d2-d1<want: lo=cy
            else: hi=cy
        c=np.array([0.5,cy]); (t1,d1),(t2,d2)=mins(c)
        r=d1+depth*EPS
        C=R.Conic(c,r,r)
        # the crossing points near P1: where the ellipse is r from c
        g=lambda t: np.hypot(*(E.pt(t)-c))-r
        qs=[]
        for way in (-1,1):
            x0,x1=t1,t1+way*2e-3
            for _ in range(100):
                m=0.5*(x0+x1)
                if (g(m)>0)==(g(x1)>0): x1=m
                else: x0=m
            qs.append(x0)
        for k,tq in enumerate(qs):
            q=E.pt(tq); tc=float(C.param(q))
            name=f"far_d{depth}_g{gap}_q{k}"
            ks.append(f"K {name} | {C.spec()} 0.0 6.283185307179586 {tc!r} | {E.spec()} 0.0 6.283185307179586 {tq!r}")
            # A: inside the circle, its arc from q on by 0.5 rad, back by the centre
            A=f"{C.spec()} {tc!r} {tc+0.5!r} S {float(c[0])!r} {float(c[1])!r} S 0 0"
            B=f"{E.spec()} {t1-0.4!r} {t1+0.4!r} S 0 0"
            lines.append(f"F {name} | {A} | {B} | {float(q[0])!r} {float(q[1])!r} | V0 | E0")
open('special2.txt','w').write("\n".join(ks+lines)+"\n")
