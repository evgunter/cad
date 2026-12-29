# fuzz: two bodies that are graphs over (x,y): lower [-2,hl], upper [hu,2]. each an extrusion of an xz outline (any turn about z) or a revolve
import random
from lib import *
def arc(p,q,b,n=24):
    (x0,y0),(x1,y1)=p,q
    if b==0: return [p,q]
    # bulge arc sample
    th=4*math.atan(b); dx,dy=x1-x0,y1-y0; ch=math.hypot(dx,dy); R=ch/(2*math.sin(th/2)); h=R*math.cos(th/2)
    cx=(x0+x1)/2-dy/ch*h; cy=(y0+y1)/2+dx/ch*h
    a0=math.atan2(y0-cy,x0-cx)
    return [(cx+R*math.cos(a0+th*i/n),cy+R*math.sin(a0+th*i/n)) if 0<i<n else (p if i==0 else q) for i in range(n+1)] if True else None
class Prof:
    """a chain x increasing, z values, bulges; own outline closed at zf (far)"""
    def __init__(s,rng,side,x0,x1,rv):
        n=rng.choice([2,3,3,4,5])
        xs=sorted(rng.sample([x0+(x1-x0)*k/12 for k in range(1,12)],n-1)); xs=[x0]+xs+[x1]
        lev=[0,0,0,0,.25,.5,.1]
        zs=[rng.choice(lev) for _ in xs]
        if rng.random()<.12: zs[rng.randrange(len(zs))]=-rng.choice([30*EPS,.05,.25])
        k=rng.randrange(len(xs)-1); zs[k]=zs[k+1]=0
        s.pts=[(x,side*z) for x,z in zip(xs,zs)]
        s.b=[]
        for i in range(len(xs)-1):
            p,q=s.pts[i],s.pts[i+1]
            fl=abs(math.atan2(q[1]-p[1],q[0]-p[0]))
            c=[0]
            if i!=k:
                c=[0,.2,-.2,.35,-.35]
                if p[1]!=q[1]:   # tangent to level at one end: half-turn angle = 2*fl
                    c+= [math.tan(fl/2),-math.tan(fl/2)]*2
                c=[b for b in c if abs(2*math.atan(b))+fl<math.pi/2-1e-3 or b==0]
            s.b.append(rng.choice(c))
        s.side=side; s.k=k; s.rv=rv
    def outline(s):
        far=-side_far*s.side if False else (2*s.side)
        x0,x1=s.pts[0][0],s.pts[-1][0]
        c=[(p[0],p[1],b) for p,b in zip(s.pts,s.b+[0])]
        c=c+[(x1,far,0),(x0,far,0)]
        # orientation: lower side=-1? chain left->right with far below is clockwise => reverse
        if far<0:
            pts=[(x,y) for x,y,_ in c]; bs=[b for *_,b in c]
            n=len(c); c=[(pts[(-i)%n][0],pts[(-i)%n][1],-bs[(-i-1)%n]) for i in range(n)]
        return loop(c)
    def sample(s):
        if not hasattr(s,'poly'):
            s.poly=[]
            for i in range(len(s.b)): s.poly+=arc(s.pts[i],s.pts[i+1],s.b[i],64)[:-1]
            s.poly.append(s.pts[-1])
        return s.poly
    def h(s,x):
        # exact on arcs
        for i in range(len(s.b)):
            p,q=s.pts[i],s.pts[i+1]
            if p[0]<=x<=q[0]:
                b=s.b[i]
                if b==0: return p[1]+(q[1]-p[1])*(x-p[0])/(q[0]-p[0])
                th=4*math.atan(b); dx,dy=q[0]-p[0],q[1]-p[1]; ch=math.hypot(dx,dy); R=ch/(2*math.sin(th/2)); hh=R*math.cos(th/2)
                cx=(p[0]+q[0])/2-dy/ch*hh; cy=(p[1]+q[1])/2+dx/ch*hh
                w=math.sqrt(max(0,R*R-(x-cx)**2))
                return cy-w if b>0 else cy+w
        return None
class Bod:
    def __init__(s,rng,side):
        want=rng.random()<.85
        while True:
            s.make(rng,side)
            if not want or all(p[1]*side>=-1e-9 for p in s.pr.sample()): break
    def make(s,rng,side):
        s.rv=rng.random()<.5
        if s.rv: s.pr=Prof(rng,side,rng.choice([0,.5]),rng.choice([1.5,2]),True)
        else: s.pr=Prof(rng,side,-2,2,False); 
        s.w=rng.choice([1,1.5,2]); s.side=side
        s.c=(0,0) if side<0 else rng.choice([(0,0),(0,0),(.25,0),(.5,.25),(1,0),(.7,1.1)])
        s.t=0 if side<0 or s.rv else rng.choice([0,0,.5,math.pi/2])
    def build(s,doc):
        return rev(doc,s.pr.outline()) if s.rv else ext(doc,s.pr.outline(),s.w)
    def loc(s,x,y):
        x-=s.c[0]; y-=s.c[1]; c,n=math.cos(s.t),math.sin(s.t)
        return (c*x+n*y,-n*x+c*y)
    def h(s,x,y):
        u,v=s.loc(x,y)
        if s.rv: return s.pr.h(math.hypot(u,v))
        return s.pr.h(u) if -s.w<=v<=0 else None
def oracle(a,b,rng):
    best=-9;N=110
    def f(x,y):
        p,q=a.h(x,y),b.h(x,y)
        return None if p is None or q is None else p-q
    pts=[(-2+4*(i+.37)/N,-2+4*(j+.61)/N) for i in range(N) for j in range(N)]
    for s in (a,b):
        for x,_ in s.pr.pts:
            for d in (0,-1e-3,1e-3,-1e-5,1e-5):
                for k in range(40):
                    if s.rv: t=k*math.pi/20+.01; q=((x+d)*math.cos(t),(x+d)*math.sin(t))
                    else:
                        v=-s.w*(k+.5)/40; c,n=math.cos(s.t),math.sin(s.t); q=(c*(x+d)-n*v,n*(x+d)+c*v)
                    pts.append((q[0]+s.c[0],q[1]+s.c[1]))
    c=[(f(*p),p) for p in pts]; c=sorted((x for x in c if x[0] is not None),reverse=True)[:20]
    for v,p in c:
        st=4/N
        while st>1e-7:
            imp=False
            for _ in range(12):
                q=(p[0]+rng.uniform(-st,st),p[1]+rng.uniform(-st,st)); w=f(*q)
                if w is not None and w>v: v,p,imp=w,q,True
            if not imp: st/=2
        best=max(best,v)
    return best

SAID=("quiet","OVERLAP","loud")
def said(r): return "quiet" if not r else "OVERLAP" if any(over(x) for x in r) else "loud"
def run(gen,tag):
    s0,n=int(sys.argv[1]),int(sys.argv[2]); tally={}; fault={}
    for seed in range(s0,s0+n):
        rng=random.Random(seed*7919+tag); g=gen(rng)
        if g is None: continue
        a,b,z,sk=g
        try:
            doc=Doc("f"); put(doc,a.build(doc),UP,(0,0,0),sk)
            put(doc,b.build(doc),mul(rot((0,0,1),b.t),UP),(b.c[0],b.c[1],z),sk)
            os.environ["R2_FAULT"]=""; r=read(doc)[0]; w=said(r)
            res={}
            for f in ("noseats","skipw,skipv"):
                os.environ["R2_FAULT"]=f; res[f]=said(read(doc)[0]) if w!="OVERLAP" else w
            os.environ["R2_FAULT"]=""
        except Exception as e:
            k="err "+type(e).__name__; tally[k]=tally.get(k,0)+1
            continue
        t="-"
        if w!="loud" or res["skipw,skipv"]=="quiet":
            o=oracle(a,b,rng)-z
            t="over" if o>4*EPS else "sound" if o<=1.01*EPS+1e-12 else "band"
        k=(t,w); tally[k]=tally.get(k,0)+1
        if w=="quiet" and res["noseats"]!="quiet": tally["quiet by this PR"]=tally.get("quiet by this PR",0)+1
        if w!="quiet" and res["noseats"]=="quiet": print("?? loud here, quiet on main",seed)
        if w!="quiet" and res["skipw,skipv"]=="quiet": fault[t]=fault.get(t,0)+1
        if (t=="over" and w=="quiet") or (t=="sound" and w=="OVERLAP"): print("!!",seed,t,w,o,r[:1],flush=True)
    print(s0,tally,"walls unread turns quiet:",fault,flush=True)
def g3(rng):
    a,b=Bod(rng,-1),Bod(rng,1); sk=rng.random()<.4
    return a,b,rng.choice([0,0,0,0,0,-30*EPS,-.6*EPS,-1e-3]),sk
if __name__=="__main__": run(g3,3)
