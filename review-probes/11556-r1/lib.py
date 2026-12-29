import sys, math, os
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'crates', 'pncad-py', 'tests'))
import pncad
from pncad import *
from placing import placed, slid, assemble_world_copies, axes_at, against
EPS=float(os.environ.get('CAD_TOLERANCE_EPS','1e-9'))
L=Formula.literal
def P(p): return (p[0]*m,p[1]*m)
def dirs(p,q,b):
    a=math.atan2(q[1]-p[1],q[0]-p[0]); t=2*math.atan(b)
    return a-t,a+t
def loop(pts):
    """pts: (x,y,bulge)"""
    pts=[(p+(0.0,))[:3] if len(p)==2 else p for p in pts]
    n=len(pts); d=[dirs(pts[i],pts[(i+1)%n],pts[i][2]) for i in range(n)]
    tan=[abs(math.sin(d[i][0]-d[i-1][1]))<1e-9 and math.cos(d[i][0]-d[i-1][1])>0 for i in range(n)]
    c=start(P(pts[0]))
    for i,(x,y,b) in enumerate(pts):
        last=i==n-1
        t = (Start.arrives_tangent() if tan[0] else Start) if last else P(pts[i+1])
        if i and tan[i]:
            c=c.tangent(); c = c.line_to(t) if b==0 else c.arc_to(End(t))
        else:
            c = c.line_to(t) if b==0 else c.arc_to(Bulge(t,b))
    return c
def prof(doc,*loops): return doc.insert(Node.profile(list(loops)))
def circ(x,y,r): return circle(P((x,y)),r*m)
def rect(x0,y0,x1,y1): return loop([(x0,y0),(x1,y0),(x1,y1),(x0,y1)])
def ext(doc,h,*loops): return doc.insert(Node.extrude(prof(doc,*loops),L(h*m)))
def rev(doc,*loops):
    "about the profile's y axis; body y is axis"
    return doc.output(doc.insert(Node.revolve(prof(doc,*loops),Pose2Def.moved('y'),Formula.angle_in(360,deg))),0)
UP=axes_at((0,0,0),(1,0,0),(0,0,1)) # y->z, z->-y
def upat(x,y,z): return axes_at((x,y,z),(1,0,0),(0,0,1))
def turnframe(ax,ang,v): return Frame.rotate_then_translate(ax,ang*rad,tuple(c*m for c in v))
def fmul(a,b):
    A=[list(c) for c in a.columns];B=[list(c) for c in b.columns]
    ao=[c.meters for c in a.origin];bo=[c.meters for c in b.origin]
    C=[[sum(A[k][r]*B[c][k] for k in range(3)) for r in range(3)] for c in range(3)]
    o=[ao[r]+sum(A[k][r]*bo[k] for k in range(3)) for r in range(3)]
    return axes_at(o,C[0],C[1])
W=turnframe((0.6,-0.3,0.7),0.8,(0.1,0.2,0.3))
def check(build,turned=False,full=False):
    """build(doc)->[(node,frame)]"""
    doc=Doc()
    parts=build(doc)
    for n,f in parts: placed(doc,n,fmul(W,f) if turned else f)
    assemble_world_copies(doc)
    try:
        ev=evaluate(doc)
        rep=run_checks(doc,ev)
    except Exception as e:
        check.co=[];check.full=[]
        return 'REFUSED', [f'{type(e).__name__}: {str(e)[:300]}'], 0
    co=[f for f in rep.findings if 'not proven for others' in f.headline]
    fs=[f for f in rep.findings if 'not proven for others' not in f.headline]
    txt=[str(f) if full else f.headline for f in fs]
    nrec=len(co)
    check.co=[f.headline for f in co]; check.full=[str(f) for f in fs]
    st='QUIET' if not fs else ('OVERLAP' if any(f.headline.endswith('one body') or ' overlap \u2014' in f.headline for f in fs) else 'LOUD')
    return st,txt,nrec
def recs(doc,ev):
    n=0
    for node in [doc.product]:
        node=getattr(node,'node',node); node=node() if callable(node) else node
        n+=sum(1 for c in ev.coincidences(node) if c.site=='census_at_rest')
    return n
def show(name,build,turns=(False,True),full=False,**k):
    for t in turns:
        s,x,n=check(build,t,full)
        print(f'{name:55s} t={int(t)} {s:8s} rec={n} {len(x)}',flush=True)
        if full or s not in('QUIET',): 
            for l in x[:6 if full else 3]: print('      ',l[:900 if full else 200])
ID=slid(0,0,0)
