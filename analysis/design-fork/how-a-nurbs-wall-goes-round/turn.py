# One rational span for a turn of any angle alpha<=2pi: theta(s)=4*atan(s), s in [-a,a], a=tan(alpha/8)
# homogeneous quartic: (X,Y,W) = (Re (1+is)^4, Im (1+is)^4, (1+s^2)^2); elevated to quintic.
import math, numpy as np
from math import comb
def bez_from_poly(f, a, n):
    # Bernstein coeffs of degree-n poly f on [-a,a] by interpolation solve
    ts=np.linspace(0,1,n+1); B=np.array([[comb(n,k)*t**k*(1-t)**(n-k) for k in range(n+1)] for t in ts])
    return np.linalg.solve(B, np.array([f(-a+2*a*t) for t in ts]))
def elevate(c):
    n=len(c)-1; return np.array([ (k/(n+1))*(c[k-1] if k>0 else 0)+(1-k/(n+1))*(c[k] if k<=n else 0) for k in range(n+2)])
def net(alpha, deg=5):
    a=math.tan(alpha/8)
    X=bez_from_poly(lambda s: ((1+1j*s)**4).real, a,4)
    Y=bez_from_poly(lambda s: ((1+1j*s)**4).imag, a,4)
    W=bez_from_poly(lambda s: (1+s*s)**2, a,4)
    if deg==5: X,Y,W=elevate(X),elevate(Y),elevate(W)
    return X,Y,W
def ev(X,Y,W,t):
    n=len(W)-1; b=[comb(n,k)*t**k*(1-t)**(n-k) for k in range(n+1)]
    w=np.dot(b,W); return np.dot(b,X)/w, np.dot(b,Y)/w
for deg in (4,5):
  print("degree",deg)
  for al_deg in (30,90,180,240,300,350,359.9,360):
    al=math.radians(al_deg); X,Y,W=net(al,deg); w=W/W[0]
    res=max(abs(math.hypot(*ev(X,Y,W,t))-1) for t in np.linspace(0,1,201))
    with np.errstate(divide='ignore',invalid='ignore'):
        r=np.hypot(X,Y)/np.abs(W)
    print(f" {al_deg:6}: min w/w0={w.min():.4f} hull radius={np.nanmax(r):.3f} resid={res:.1e}")
X,Y,W=net(2*math.pi,5); print("full quintic pts",[(round(x/w,6),round(y/w,6)) for x,y,w in zip(X,Y,W)],"w",np.round(W/W[0],6))
# C1 across seam: derivative wrt t at t=0 and t=1
h=1e-6
p0=ev(X,Y,W,0);p1=ev(X,Y,W,h);q1=ev(X,Y,W,1);q0=ev(X,Y,W,1-h)
print("d/dt at 0",((p1[0]-p0[0])/h,(p1[1]-p0[1])/h),"at 1",((q1[0]-q0[0])/h,(q1[1]-q0[1])/h))
print("speed ratio mid/end full turn:", (4/(1+0))/(4/(1+1)))
# refine the same map: split quintic full turn into 4 equal-s spans, hull radius
def decast(P,t):
    P=[np.array(p,float) for p in P]; L=[P[0]]; R=[P[-1]]
    while len(P)>1:
        P=[(1-t)*P[i]+t*P[i+1] for i in range(len(P)-1)]; L.append(P[0]); R.append(P[-1])
    return L,R[::-1]
H=list(zip(X,Y,W))
L,R=decast(H,0.5); LL,LR=decast(L,0.5)
for name,seg in (("half",L),("quarter-of-s outer",LL),("quarter-of-s inner",LR)):
    seg=np.array(seg); print(name,"hull radius",np.max(np.hypot(seg[:,0],seg[:,1])/seg[:,2]).round(3),"min w ratio",(seg[:,2].min()/seg[:,2].max()).round(3))
# standard quadratic quarter: C1 in projected space at double knot? speed at ends equal -> yes; C2?
# second derivative mismatch at seam (C2?) and cubic/quadratic limits
print("d2theta/ds2 at s=-1,+1:", 8/4, -8/4)
# lowest-degree classical nets: quadratic w=cos(alpha/2) >0 iff alpha<180; cubic elevation (1+2w)/3>0 iff alpha<240
for al in (90,179,181,239,241):
    w=math.cos(math.radians(al)/2); print(al,"quad w",round(w,4),"cubic w",round((1+2*w)/3,4))
