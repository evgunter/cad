# upright side, 45-degree chamfer of leg c; a flat of vanishing width at the side/chamfer corner D, at angle g from the side
import numpy as np
from sec import X,Y,h
best=[]
for c in (.2,.4,.5,.6,.8,1.,1.3,1.6,2.):
    B=(X>=0)&(X-Y>=c); s2=2**.5
    C=B&((X-Y-c)/s2<=1)&(X+Y<=c); base=C|(B&(X<=1))
    row=[]
    for g in (10,22.5,35):
        g=np.radians(g); u=np.array([np.sin(g),np.cos(g)]); m=np.array([u[1],-u[0]])
        d=X*m[0]+(Y+c)*m[1]; v=np.array([c*np.tan(g),0])
        w=B&(d<=1)&((X-v[0])*u[0]+Y*u[1]<=0)
        row.append(round(float((w&~base).sum()*h*h),3))
    best.append((c,row))
print(best)
# facetted against true round, larger radii: own-edge rule and line rule
from sec import mat
for r in (.6,1.,1.5,2.):
    ref={k:mat(0,r,k,'rd') for k in 'VE'}
    for n in (2,4,16):
        th=np.linspace(np.pi,np.pi/2,n+1); pts=[np.array([r+r*np.cos(q),-r+r*np.sin(q)]) for q in th]
        B=X>=0; V=X<=1; E=(X<=1)&(Y<=-r)
        for p,q in zip(pts,pts[1:]):
            u=(q-p)/np.linalg.norm(q-p); m=np.array([u[1],-u[0]]); d=(X-p[0])*m[0]+(Y-p[1])*m[1]
            B=B&(d>=0); v=p-p[1]/u[1]*u
            al=lambda a:(X-a[0])*u[0]+(Y-a[1])*u[1]
            V=V|((d<=1)&(al(v)<=0)); E=E|((d<=1)&(al(q)<=0)&(al(p)>=0))
        print(r,n,'line',round(float(((V&B)^ref['V']).sum()*h*h),3),'own edge',round(float(((E&B)^ref['E']).sum()*h*h),3))
