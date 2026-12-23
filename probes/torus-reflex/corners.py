import numpy as np

def brentq(f,a,b):
    fa=f(a)
    for _ in range(100):
        m=(a+b)/2;fm=f(m)
        if fa*fm<=0:b=m
        else:a,fa=m,fm
    return (a+b)/2
R,r=2.,.5
psi=lambda p:(np.hypot(p[0],p[2])-R)**2+p[1]**2-r*r
def grad(p):
    h=np.hypot(p[0],p[2]);k=2*(h-R)/h
    return np.array([k*p[0],2*p[1],k*p[2]])
d=np.array([0,.3,1.]);d/=np.linalg.norm(d)
c=np.array([0,.25,2.]);w=.01
s=np.cross(d,[1,0,0])  # other side normal
for sd in(-1,1):       # oblique side
  for sx in(-1,1):
    o=c+sx*w*np.array([1,0,0])+sd*w*s
    f=lambda t:psi(o+t*d)
    ts=np.linspace(-1.2,1.2,4001);v=[f(t) for t in ts]
    roots=[brentq(f,ts[i],ts[i+1]) for i in range(4000) if v[i]*v[i+1]<0]
    for k,t in enumerate(roots):
      V=o+t*d;N=grad(V);N/=np.linalg.norm(N)
      ps=sd*s                      # partner outward normal of bar (oblique side)
      e=np.cross(N,ps);e/=np.linalg.norm(e)
      if e[0]*sx>0:e=-e           # toward the other end of E
      sp=np.cross(N,[1,0,0]);sp/=np.linalg.norm(sp)
      if sp@(sd*s)>0:sp=-sp
      hole=np.degrees(np.arccos(e@sp))
      dd=d if f(t+1e-4)<0 else -d  # into the tube
      pa=np.degrees(np.arccos(e@dd))
      print(sd,sx,k,V.round(6),"torus",round(360-hole,3),"partner",round(pa,3),"cross",round(np.degrees(np.arccos(abs(N@ps))),2),"rate",round(N@dd,4))
