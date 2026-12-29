import sys, math, os
R="/root/.local/share/cad-work/rev-11556-r2/cad"
sys.path[:0]=["/tmp/claude-0/s/673036790613/scratchpad/rev-11556-r2", R+"/crates/pncad-py/tests"]
from pncad import *
import pncad
from placing import axes_at, placed, slid, assemble_world_copies
EPS=float(os.environ.get("CAD_TOLERANCE_EPS","1e-9"))
def P(p): return (p[0]*m,p[1]*m)
def loop(c):
    """corners (x,y,bulge of the side leaving); a smooth joint is declared"""
    c=[(p[0],p[1],p[2] if len(p)>2 else 0) for p in c]
    n=len(c); d=[]
    for i in range(n):
        p,q=c[i],c[(i+1)%n]; a=math.atan2(q[1]-p[1],q[0]-p[0]); h=2*math.atan(p[2]); d.append((a-h,a+h))
    smooth=[abs(math.sin((d[i][0]-d[i-1][1])/2))<1e-9 for i in range(n)]
    s=start(P(c[0]))
    for i in range(n):
        b=c[i][2]
        if i==n-1: t=Start.arrives_tangent() if smooth[0] else Start
        else: t=P(c[i+1])
        if i and smooth[i]: s=s.tangent()
        s = s.line_to(t) if b==0 else s.arc_to(End(t) if i and smooth[i] else Bulge(t,b))
    return s
def ext(doc,loops,h):
    return doc.insert(Node.extrude(doc.insert(Node.profile(loops if isinstance(loops,list) else [loops])),Formula.literal(h*m)))
def rev(doc,l,ang=None):
    a=Formula.turn() if ang is None else Formula.literal(ang*rad)
    return doc.output(doc.insert(Node.revolve(doc.insert(Node.profile(l)),Pose2Def.moved("y"),a)),0)
def revn(doc,l): return doc.insert(Node.revolve(doc.insert(Node.profile(l)),Pose2Def.moved("y"),Formula.turn()))
def rot(ax,t):
    n=math.sqrt(sum(a*a for a in ax)); x,y,z=[a/n for a in ax]; c,s=math.cos(t),math.sin(t); C=1-c
    return [[c+x*x*C,x*y*C-z*s,x*z*C+y*s],[y*x*C+z*s,c+y*y*C,y*z*C-x*s],[z*x*C-y*s,z*y*C+x*s,c+z*z*C]]
FAST=True
I=[[1,0,0],[0,1,0],[0,0,1]]
def ap(M,v): return [sum(M[i][j]*v[j] for j in range(3)) for i in range(3)]
def mul(A,B): return [[sum(A[i][k]*B[k][j] for k in range(3)) for j in range(3)] for i in range(3)]
UP=[[1,0,0],[0,0,-1],[0,1,0]]  # own y -> world z, own z -> -y
SK=rot((.6,-.3,.7),.8)
def put(doc,b,M=I,t=(0,0,0),skew=False):
    if skew: M=mul(SK,M); t=[a+c for a,c in zip(ap(SK,t),(.1,.2,.3))]
    col=lambda j:[M[i][j] for i in range(3)]
    if M==I: return placed(doc,b,slid(*t))
    return placed(doc,b,axes_at(tuple(t),col(0),col(1)))
def read(doc,full=False):
    """at-rest findings alone (each a string), and the evaluation"""
    assemble_world_copies(doc)
    ev=evaluate(doc)
    fs=run_checks(doc,ev,ChecksConfig(unproven_coincidence=Advisory.Off,connectedness=Advisory.Off,unused=Advisory.Off) if FAST else None).findings
    global UNPROVEN,ALL
    ALL=[str(f) for f in fs]
    UNPROVEN=[x for x in ALL if "unproven-coincidence" in x]
    return [x for x in ALL if "unproven-coincidence" not in x and "connectedness" not in x],ev
def over(s): return " overlap" in s and "whether" not in s and "could not look" not in s
def kinds(out):
    k=[]
    for s in out:
        k.append("OVERLAP" if over(s) else "touch" if "unrecorded contact" in s else "undecided" if "undecid" in s or "could not look" in s else s[:80])
    return {x:k.count(x) for x in set(k)}
def two(la,ha,lb,hb,t,skew=False,Ma=I,Mb=I,ta=(0,0,0)):
    doc=Doc("r2"); a=ext(doc,la,ha); b=ext(doc,lb,hb)
    put(doc,a,Ma,ta,skew); put(doc,b,Mb,t,skew)
    return read(doc)[0]
