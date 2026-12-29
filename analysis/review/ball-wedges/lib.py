import sys,os,math,re,time,json,signal,resource
sys.path[:0]=[os.environ['STAGE'],os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../../crates/pncad-py/tests')]
from pncad import *
import pncad
from placing import axes_at,slid,placed
from measuring import pinned
L=lambda v:Formula.length_in(v,m)
open_at=Open.at if hasattr(Open,"at") else start
I=lambda:slid(0,0,0)
def rot(a,o=(0,0,0)):
    a=math.radians(a);s,c=math.sin(a),math.cos(a)
    if a==0: s,c=0.,1.
    if abs(abs(a)-math.pi)<1e-15: s,c=0.,-1.
    return axes_at(o,(c,s,0),(-s,c,0))
def ring(d,R=1.,r=.3,seam=0,f=None,wall=None):
    n=Node.tube(L(R),TubeWindow.full(),L(r)) if wall is None else Node.hollow_tube(L(R),TubeWindow.full(),L(r),L(wall))
    return placed(d,d.insert(n),f or rot(seam))
def box(d,x,y,z,f=None):
    p=d.insert(Node.polygon([(L(x[0]),L(y[0])),(L(x[1]),L(y[0])),(L(x[1]),L(y[1])),(L(x[0]),L(y[1]))]))
    b=d.insert(Node.extrude(p,L(z[1]-z[0])))
    return placed(d,b,f or slid(0,0,z[0]))
def poly(d,pts,z):
    b=d.insert(Node.extrude(d.insert(Node.polygon([(L(a),L(b)) for a,b in pts])),L(z[1]-z[0])))
    return placed(d,b,slid(0,0,z[0]))
def cyl(d,r,h,f=None):   # extruded circle
    b=d.insert(Node.extrude(d.insert(Node.profile(circle((L(0),L(0)),L(r)))),L(h)))
    return placed(d,b,f or I())
def rev(d,pts,f=None):   # full revolve about own y; pts (radius,height)
    p=d.insert(Node.polygon([(L(a),L(b)) for a,b in pts]))
    b=d.insert(Node.revolve(p,Pose2Def.moved('y'),Formula.turn_over(1)))
    return placed(d,d.output(b,0),f or I())
U=lambda d,*a:d.insert(Node.union(list(a)))
S=lambda d,a,*t:d.insert(Node.subtract(a,list(t)))
X=lambda d,*a:d.insert(Node.intersect(list(a)))
def sig(d,n,vol=True,names=False,port=None):
    if os.environ.get('EPS'): d.apply(DocEdit.set_tolerance(float(os.environ['EPS'])))
    ev=evaluate(d); out={}
    if not ev.succeeded(n):
        try: ev.value(n)
        except Exception as e: return {'ERR':re.sub(r'\s+',' ',str(e))[:230]}
    v=ev.value(n)
    if port is not None:
        b=v.split()[port]; w=d.output(n,port)
    else: b=v.body(); w=n
    if b is None: return {'empty':1}
    f,e,vv=ev.all_faces(w),ev.all_edges(w),ev.all_vertices(w)
    def tie(ns):
        c=0
        for x in ns:
            try:
                if 'nique' not in repr(ev.denotation(w,x)): c+=1
            except Exception: c+=1000
        return c
    out['fev']=(len(f),len(e),len(vv)); out['ties']=(tie(f),tie(e),tie(vv))
    mesh=b.tessellate(0.004*m)
    out['cells']=(mesh.patch_count,len(mesh.boundaries))
    P=[tuple(c.meters for c in p) for p in mesh.positions]
    s=0
    from collections import Counter
    ed=Counter()
    for a,bb,c in mesh.triangles:
        A,B,C=P[a],P[bb],P[c]
        s+=A[0]*(B[1]*C[2]-B[2]*C[1])-A[1]*(B[0]*C[2]-B[2]*C[0])+A[2]*(B[0]*C[1]-B[1]*C[0])
        for q in((a,bb),(bb,c),(c,a)): ed[q]+=1
    out['mv']=round(s/6,4); out['wt']=all(ed[(j,i)]==k for (i,j),k in ed.items())
    try: b.validate(); out['ok']=True
    except Exception as x: out['ok']=str(x)[:150]
    if vol:
        q=b.mass_properties(Settle.resolution(1e-5*m).within(65536.)).met(); out['v']=repr(q.volume)[:60]
    import hashlib
    nn=sorted(re.sub(r'\d+:[0-9a-f]{16}','H',x) for x in f+e+vv)
    out['nh']=hashlib.md5('|'.join(nn).encode()).hexdigest()[:8]
    if os.environ.get('NAMES'): out['names']=nn
    return out
