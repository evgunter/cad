import math, sys, time, os
import numpy as np
from pncad import *
import pncad as P
THREADS, SCREW = VarName("threads"), VarName("screw")
FLAT, ROUND = SurfaceKind.Plane, SurfaceKind.Cylinder
DEPTH = 5/8*math.sqrt(3)/2
TABLE = {"M1.6":(1.6,.35),"M1.8":(1.8,.35),"M2":(2,.4),"M2.2":(2.2,.45),"M2.5":(2.5,.45),"M3":(3,.5),"M3.5":(3.5,.6),"M4":(4,.7),
 "M4.5":(4.5,.75),"M5":(5,.8),"M6":(6,1),"M7":(7,1),"M8":(8,1.25),"M9":(9,1.25),"M10":(10,1.5),"M11":(11,1.5),"M12":(12,1.75),
 "M14":(14,2),"M16":(16,2),"M18":(18,2.5),"M20":(20,2.5),"M22":(22,2.5),"M24":(24,3)}
ZERO=(0*mm,0*mm)
def newdoc(size="M6", name="d"):
    doc=Doc(name)
    doc.apply(DocEdit.declare_var(THREADS,VarDecl.threads(ThreadTable.iso_metric_coarse())))
    d=VarDecl.thread_size(THREADS,size) if isinstance(size,str) else VarDecl.thread_size(THREADS,diameter=size[0]*mm,pitch=size[1]*mm)
    doc.apply(DocEdit.declare_var(SCREW,d)); return doc
def resize(doc,size): return doc.apply(DocEdit.define_var(SCREW,VarDecl.thread_size(THREADS,size)))
def lens(doc,t): return doc.parse_formula(t) if isinstance(t,str) else t*mm
def cyl(doc,across,h,at=ZERO):
    r=doc.parse_formula(f"({across})/2") if isinstance(across,str) else across/2*mm
    return doc.insert(Node.extrude(doc.insert(Node.profile([circle(at,r)])),lens(doc,h)))
def plate(doc,across,h,side=13,at=ZERO):
    r=doc.parse_formula(f"({across})/2") if isinstance(across,str) else across/2*mm
    return doc.insert(Node.extrude(doc.insert(Node.profile([rectangle(ZERO,side*mm,side*mm),circle(at,r)])),h*mm))
def names(doc,body,ev=None):
    ev=ev or evaluate(doc)
    f=ev.select_where(body,Selector.of(NamePat.of_kind(EntityKind.Face)),[GeomPred.surface_kind(FLAT)])
    e=ev.select_where(body,Selector.of(NamePat.of_kind(EntityKind.Edge)),[GeomPred.adjacent_kinds(FLAT,ROUND)])
    return f,e
def top(doc,body,which="End",ev=None):
    f,e=names(doc,body,ev)
    return [n for n in f if which in n][0],[n for n in e if which in n][0]
def checks(ev,t):
    out=[]
    for c in (t.checks if hasattr(t,"checks") else t):
        try:
            v=ev.value(c).assertion()
            m=lambda x: None if x is None else round(x*1e3,6)
            out.append(("OK" if v.holds else "FAIL" if v.holds is False else "UNDEC")+f"({m(v.measured)} vs {m(v.bound)})")
        except EvaluationError as e: out.append("ERR:"+getattr(e,"variant",getattr(e,"kind","?"))+":"+str(e)[-140:])
    return out
def err(ev,n):
    try: ev.value(n).body(); return None
    except Exception as e: return type(e).__name__+": "+str(e)
def prof(u,D,Pt,f):
    """radius of ISO basic external profile of crest D/2+f/2 at phase u (fraction of pitch, crest centred at 0)"""
    R=D/2+f/2; H=math.sqrt(3)/2*Pt
    u=np.abs(((u+.5)%1)-.5)   # distance from crest centre, in pitches
    r=R-(u-1/16)*Pt/math.tan(math.radians(30))
    return np.clip(r,R-5/8*H,R)
def mesh(ev,n,ch=0.01):
    m=ev.value(n).body().tessellate(ch*mm)
    return np.array([[c.in_unit(mm) for c in p] for p in m.positions]),np.array(m.triangles)
def vol(ev,n): return ev.value(n).body().mass_properties(Question(Settle.Resolution(1e-3*mm))) 
def phase(p,Pt,c=(0,0),hand=1):
    th=np.arctan2(p[:,1]-c[1],p[:,0]-c[0]); return p[:,2]/Pt-hand*th/(2*math.pi)
def fit_phase(p,D,Pt,f,hand=1,c=(0,0)):
    """best phase and max residual of r - prof"""
    r=np.hypot(p[:,0]-c[0],p[:,1]-c[1]); u=phase(p,Pt,c,hand)
    best=(9,0)
    g=np.linspace(0,1,401)
    for a in g:
        m=np.max(np.abs(r-prof(u-a,D,Pt,f)))
        if m<best[0]: best=(m,a)
    w=1/400
    for _ in range(40):
        for a in (best[1]-w,best[1]+w):
            m=np.max(np.abs(r-prof(u-a,D,Pt,f)))
            if m<best[0]: best=(m,a)
        w*=.6
    return best
def winding(V,T,Q):
    """generalized winding numbers"""
    out=np.zeros(len(Q)); A=V[T[:,0]];B=V[T[:,1]];C=V[T[:,2]]
    for i,q in enumerate(Q):
        a,b,c=A-q,B-q,C-q
        la,lb,lc=[np.linalg.norm(x,axis=1) for x in(a,b,c)]
        n=np.einsum('ij,ij->i',a,np.cross(b,c))
        d=la*lb*lc+np.einsum('ij,ij->i',a,b)*lc+np.einsum('ij,ij->i',b,c)*la+np.einsum('ij,ij->i',c,a)*lb
        out[i]=np.sum(2*np.arctan2(n,d))/(4*math.pi)
    return out
def mvol(V,T):
    a,b,c=V[T[:,0]],V[T[:,1]],V[T[:,2]]
    return np.einsum('ij,ij->i',a,np.cross(b,c)).sum()/6
