# a round of radius r<t in place of an edge, against n flats tangent-inscribed; upright side, line rule
import numpy as np
from sec import X,Y,h,t,mat
r=.6
ref=mat(0,r,'V','rd')
for n in (1,2,4,8,16):
    th=np.linspace(np.pi,np.pi/2,n+1); pts=[np.array([r+r*np.cos(q),-r+r*np.sin(q)]) for q in th]
    B=X>=0; W=[]
    for p,q in zip(pts,pts[1:]):
        u=(q-p)/np.linalg.norm(q-p); m=np.array([u[1],-u[0]]); d=(X-p[0])*m[0]+(Y-p[1])*m[1]
        B=B&(d>=0)
        s=-p[1]/u[1]; v=p+s*u          # where this flat, carried on, meets the top
        W.append((d<=t)&((X-v[0])*u[0]+(Y-v[1])*u[1]<=0))
    M=B&((X<=t)|np.any(W,0))
    print(n,round(float((M^ref).sum()*h*h),4))
