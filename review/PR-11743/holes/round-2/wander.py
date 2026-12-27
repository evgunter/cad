"""The shaft's short arc restated on a whole spline that agrees with it only between its vertices.  R=10mm, ellipse z=20+10 tan(.6) cos a"""
from mut import *
import glob
T=np.tan(.6); a0=.5
def ell(a): return np.c_[10*np.cos(a),10*np.sin(a),20+10*T*np.cos(a)]
for p in sorted(glob.glob("arc/arcs-*.step")):
    seam=float(p.split("-",1)[1][:-5]); f0=F(p); u=eps(f0)
    # the short arc: the edge on a spline whose ends are nearest
    es=[e for e in f0.edges() if "B_SPLINE_CURVE" in f0.r[ref(args(f0.r[e])[3])]]
    e=min(es,key=lambda e:np.linalg.norm(f0.vert(ref(args(f0.r[e])[1]))-f0.vert(ref(args(f0.r[e])[2]))))
    z1=-10*T*np.sin(a0+seam/2); mid=a0+seam/2; zm=20+10*T*np.cos(mid)
    def helix(a): return np.c_[10*np.cos(a),10*np.sin(a),zm+z1*(a-mid)]
    def lean(k):  # section by another plane holding the tangent at the middle
        P=ell(np.array([mid]))[0]; t=np.array([-10*np.sin(mid),10*np.cos(mid),z1]); t/=np.linalg.norm(t)
        r=np.array([np.cos(mid),np.sin(mid),0]); b=np.cross(t,r); n=np.cos(k)*np.array([-np.sin(.6),0,np.cos(.6)]); 
        w=np.array([-np.sin(.6),0,np.cos(.6)]); w=w-(w@t)*t; w/=np.linalg.norm(w); v=np.cross(t,w); n=np.cos(k)*w+np.sin(k)*v
        return lambda a:np.c_[10*np.cos(a),10*np.sin(a),P[2]-(n[0]*(10*np.cos(a)-P[0])+n[1]*(10*np.sin(a)-P[1]))/n[2]]
    def out(a): X=ell(a); g=np.maximum(a-(a0+seam),0)**3+0; return X+np.c_[3*g,-2*g,5*g]
    K={"ellipse":ell,"helix":helix,"lean.1":lean(.1),"lean.4":lean(.4),"lean-.6":lean(-.6),"out":out}
    for k,fn in K.items():
        for span in (.3,2.):
            a=np.linspace(a0-.1*span,a0+seam+span,401); s=np.linspace(a0,a0+seam,50)
            dev=np.linalg.norm(fn(s)-ell(s),axis=1).max()
            f=F(p); q=fitc(fn(a)); putcurve(f,e,q); save(f,f"arc/w-{k}-{span:g}-{seam:g}.step")
            print(f"w-{k}-{span:g}-{seam:g} print off the ellipse over the edge: {dev/u:.3g} u",flush=True)
