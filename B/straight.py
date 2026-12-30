# "Straight": inside the last t below the opened face a wall's inner side follows the moved face or goes straight
# out from where the moved face is t below, whichever leaves less wall. t=1, opened face y=0.
import numpy as np
from sec import X,Y,h
def sect(faces,B):   # faces: (point, unit direction going up)
    M=np.zeros_like(B)
    for p,u in faces:
        m=np.array([u[1],-u[0]]); d=(X-p[0])*m[0]+(Y-p[1])*m[1]
        w=B&(d<=1)
        if u[0]>1e-12: # leans in: moved face at depth 1, then straight out
            q=p+m; foot=q[0]+(-1-q[1])*u[0]/u[1] if u[1]>1e-9 else None
            w&=(Y<-1)|(X<=foot)
        M|=w
    return M
def body(pts):
    B=np.ones_like(X,bool); F=[]
    for p,q in zip(pts,pts[1:]):
        u=(q-p)/np.linalg.norm(q-p); F.append((p,u)); B&=((X-p[0])*u[1]-(Y-p[1])*u[0])>=0
    return F,B
A=lambda *v:np.array(v,float)
def wall(a,c,extra=()):
    a=np.radians(a); up=A(np.sin(a),np.cos(a)); D=-c*up
    pts=[D-3*up,D]+[D+A(*e) for e in extra]+([A(c,0)] if c else [])
    return sect(*body(pts))
area=lambda S:round(float(S.sum()*h*h),3)
for a in(-20,0,10,20):
    z=wall(a,0); print('lean in',a,'differs from no chamfer',[area(wall(a,c)^z) for c in(.01,.05,.1,.2,.4,.6,.8,1,1.3)])
print('tiny flat between side and chamfer',[[area(wall(0,c,[(e*np.sin(np.radians(g)),e*np.cos(np.radians(g)))])^wall(0,c)) for g in(10,22.5,35)] for e in(1e-4,) for c in(.4,.5,.6,.8,1.,1.3)])
for r in(.6,1.,1.5):
    q=(X<r)&(Y>-r); R=np.hypot(X-r,Y+r); B=(X>=0)&~(q&(R>r))
    ref=B&((X<=1)|(q&(r-R<=1)))
    out=[]
    for n in(2,4,16,64):
        th=np.linspace(np.pi,np.pi/2,n+1); pts=[A(0,-3)]+[A(r+r*np.cos(k),-r+r*np.sin(k)) for k in th]
        out.append(area(sect(*body(pts))^ref))
    print('round',r,'as n flats against the round',out)
# square, line rule: legs of the chamfer (equal legs) whose own end shows past the side's inner side under the rim
for a in(-10,-5,0,5,10,20):
    ar=np.radians(a); up=A(np.sin(ar),np.cos(ar)); n=A(np.cos(ar),-np.sin(ar)); lo=hi=None
    for c in np.arange(.005,3,.005):
        D=-c*up; E=A(c,0); u=(E-D)/np.linalg.norm(E-D); m=A(u[1],-u[0]); foot=E+m
        # side's end strip meets the chamfer's strip inside the side's wall -> two pieces show
        chip=foot@n>1
        # chamfer's strip where the side's inner side stands: is that below the side's own end?
        s=(1-E@n)/(m@n) if m@n>0 else 9; low=(E+s*m)@up < min(0,1e9)-1e-9 if a>=0 else (E+s*m)[1]<-1e-9
        ok=chip and s>1e-9 and low
        if ok: lo=lo or c; hi=c
    print('lean',a,'chip for legs',lo and round(lo,2),'to',hi and round(hi,2))
