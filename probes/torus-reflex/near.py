# psi_T across the partner plane piece, read in columns parallel to O (dir b), from E; sampled, not enclosed
import numpy as np
exec(open('probes/torus-reflex/corners.py').read().split("d=np.array")[0])
def bis(f,a,b):
    fa=f(a)
    if fa*f(b)>0:return None
    for _ in range(80):
        m=(a+b)/2;fm=f(m)
        if fa*fm<=0:b=m
        else:a,fa=m,fm
    return(a+b)/2
def piece(V,x,b,xs,h,n=60):
    """columns V+s*x along +b from the curve psi=0; min rate toward inside, whether psi keeps one sign"""
    worst=1e9;ok=True
    for s in xs:
        f=lambda t:psi(V+s*x+t*b); t0=bis(f,-.02,.02)
        if t0 is None: return None,False
        for t in np.linspace(0,h,n)[1:]:
            p=V+s*x+(t0+t)*b; g=grad(p)
            r=-(g@b)/np.linalg.norm(g); worst=min(worst,r); ok&=psi(p)<0
    return worst,ok
d=np.array([0,.3,1.]);d/=np.linalg.norm(d);c=np.array([0,.25,2.]);s0=np.cross(d,[1,0,0])
X=np.array([1.,0,0])
for sd in(-1,1):
  for z in(0,1):
    o=c+.01*X+sd*.01*s0; f=lambda t:psi(o+t*d)
    ts=np.linspace(-1.2,1.2,2001);rs=[bis(f,ts[i],ts[i+1]) for i in range(2000) if f(ts[i])*f(ts[i+1])<0]
    t=rs[z];V=o+t*d;b=d if f(t+1e-4)<0 else -d
    for h in(1e-3,5e-3):
      own=piece(V,X,b,-np.linspace(0,h,15),h)            # the bar's side
      # oblique partners, convex: O turned in the plane by +-a, crossing-free
      obl=[]
      for a in(-30,30,60):
        bb=b*np.cos(np.radians(a))+X*np.sin(np.radians(a)); obl.append(round(piece(V,X,bb,-np.linspace(0,h,15),h)[0],3))
      print("corner",sd,z,"h",h,"min sine %.3f one sign %s"%own,"oblique -30,+30,+60:",obl)
    # crossing neighbours: partner holds points past V (s>0), on the torus face's side
    for name,D in(("on E's continuation",0.),("off it, tilted 5deg",np.radians(5))):
      q=[V+2e-3*X*np.cos(D)+k*b+2e-3*np.sin(D)*b for k in(-1e-4,1e-4+2e-3*np.sin(D))]
      print("   ",name,"psi at two partner points past V:",*["%.2e"%psi(p) for p in q])
    # partner whose O leaves V inward, then bends back out across the tube at .004
    pts=[V-1e-4*X+ (u-u*u/.004)*b*1 for u in np.linspace(0,.006,7)]
    print("    bent back out:",*["%.1e"%psi(p) for p in pts])
