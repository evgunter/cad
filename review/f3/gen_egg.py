"""Spheroids against bricks: writes cases on stdout, what each should be in the json."""
import sys,json,math,random
from vol import *
kind,seed,N,eps,out=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]),float(sys.argv[4]),sys.argv[5]
r=random.Random(seed); want={}
lg=lambda a,b: math.exp(r.uniform(math.log(a),math.log(b)))
def rdir():
    while 1:
        v=tuple(r.gauss(0,1) for _ in range(3))
        if nrm(v)>1e-3: return unit(v)
def radii():
    big=r.choice([1.0,1.0,100.0,lg(0.02,100)]); k=r.choice([1.5,3,10,100.0,lg(1.001,100)])
    small=big/k
    if small<2e-3*(eps/1e-9)**.5: small=big/3
    return (big,small) if r.random()<.5 else (small,big)
def mv(cols,t): return "mv "+" ".join(repr(float(x)) for c in cols for x in c)+" "+" ".join(repr(float(x)) for x in t)
def rigid():
    ax=rdir(); th=r.uniform(0,6.28); far=r.choice([0,1,10,300.0])
    c,s=math.cos(th),math.sin(th)
    R=[add(sc(e,c),sc(cross(ax,e),s),sc(ax,dot(ax,e)*(1-c))) for e in ((1,0,0),(0,1,0),(0,0,1))]
    return mv(R,sc(rdir(),far))
def put(label,prog,**w):
    print(label,"|",prog); want[label]=w
def direction(ac):
    """a direction of the unit ball's, and its plane normal in space"""
    a,c=ac; q=r.random()
    if q<.12: u=(0,r.choice([1,-1]),0)
    elif q<.24: t=r.uniform(.3,5.9); u=(math.cos(t),0,math.sin(t))
    elif q<.34: # beside the seam, which stands at azimuth zero
        t=lg(1e-7,.1)*r.choice([1,-1]); l=r.uniform(-1.3,1.3); u=(math.cos(l)*math.cos(t),math.sin(l),math.cos(l)*math.sin(t))
    elif q<.44: # beside a pole
        t=r.uniform(.3,5.9); l=(PI/2-lg(1e-7,.1))*r.choice([1,-1]); u=(math.cos(l)*math.cos(t),math.sin(l),math.cos(l)*math.sin(t))
    else: u=rdir()
    n=unit((u[0]/a,u[1]/c,u[2]/a))
    return u,n,math.sqrt((a*n[0])**2+(c*n[1])**2+(a*n[2])**2)
for i in range(N):
    a,c=ac=radii(); F=3*max(a,c); vol=a*a*c; VA=4/3*PI*vol; S=(a,c,a)
    pre=f"egg {a!r} {c!r}"; tail=""
    if r.random()<.3: tail=rigid()
    if kind=="touch":
        u,n,h=direction(ac)
        k=r.choice([0,0,.1,.5,.9,-.1,-.5,-.9,1.5,-1.5,4,-4,9,-9,10.5,12,20,50,100,-10.5,-12,-20,-50,-100,-1000,-1e5])
        d=h+k*eps
        e1=unit(cross(n,(0.3,0.5,0.7))); e2=cross(n,e1)
        q=(a*u[0],c*u[1],a*u[2])
        # where the brick's own side lies beside the touch
        m=20*eps; near=2*math.sqrt(2*max(a,c)**2/min(a,c)*m)
        side=r.choice([F,F,F,F,near*lg(.01,30),lg(1e-6,1)*min(a,c)])
        at=add(q,sc(n,d-dot(n,q)))
        # the touch at (side) from the brick's x end
        o=at
        prog=f"{pre} {tail} brick {-side!r} {F!r} {-F!r} {F!r} 0 {F!r} {mv((e1,e2,n),o)} {tail} ops"
        VB=(side+F)*2*F*F
        depth=max(0,-k*eps/h)
        VI=cap(depth)*vol if side==F else None
        put(f"t{i}",prog,A=VA,B=VB,I=VI,k=k,say=f"a {a:.5g} c {c:.5g} u {u} h {h:.4g} k {k} side {side:.3g} {'moved' if tail else ''}",eps=eps,scale=max(a,c))
    if kind=="nick":
        u,n,h=direction(ac)
        m=r.choice([lg(1e-7,1),lg(30*eps,1e-3)])
        # the brick's edge passes the unit ball at the depth m under u's point, along a direction across it
        n1=unit(add(n,sc(rdir(),r.choice([.3,1.,2.])))); e=unit(cross(n1,rdir())); n2=cross(e,n1)
        if dot(n1,n)<0: n1=sc(n1,-1)
        if dot(n2,n)<0: n2=sc(n2,-1)
        p=sc((a*u[0],c*u[1],a*u[2]),1-m)
        d1,d2=dot(n1,p),dot(n2,p)
        f=(n1,n2,cross(n1,n2))
        o=p
        prog=f"{pre} {tail} brick 0 {F!r} 0 {F!r} {-F!r} {F!r} {mv(f,o)} {tail} ops"
        VI=wedge(tuple(x*y for x,y in zip(S,n1)),d1,tuple(x*y for x,y in zip(S,n2)),d2)*vol
        put(f"n{i}",prog,A=VA,B=2*F**3,I=VI,k=-9999,say=f"a {a:.5g} c {c:.5g} m {m:.3g} {'moved' if tail else ''}",eps=eps,scale=max(a,c),depth=m*min(a,c))
    if kind=="corner":
        u,n,h=direction(ac); m=lg(1e-5,1)
        f1=unit(add(n,sc(rdir(),.9))); e=unit(cross(f1,rdir())); f2=cross(e,f1); fs=[f1,f2,cross(f1,f2)]
        fs=[x if dot(x,n)>0 else sc(x,-1) for x in fs]
        if dot(cross(fs[0],fs[1]),fs[2])<0: fs=[fs[1],fs[0],fs[2]]
        p=sc((a*u[0],c*u[1],a*u[2]),1-m)
        w=[2*m*a+.2*a*math.sqrt(m),2*m*c+.2*c*math.sqrt(m),2*m*a+.2*a*math.sqrt(m)]
        L=F if r.random()<.6 else r.uniform(.2,1.5)*min(a,c)
        prog=f"{pre} brick 0 {L!r} 0 {L!r} 0 {L!r} {mv(fs,p)} mc 40 "+" ".join(f"{p[j]-w[j]!r} {p[j]+w[j]!r}" for j in range(3))+" ops"
        put(f"c{i}",prog,A=VA,B=L**3,I=None,k=-9999,say=f"a {a:.5g} c {c:.5g} m {m:.3g} L {L:.3g}",eps=eps,scale=max(a,c))
    if kind=="many":
        # a box about the centre cutting several sides, its caps apart or across each other
        b=[]
        for _ in range(3): b+=[r.choice([-3,-r.uniform(.2,.97)]),r.choice([3,r.uniform(.2,.97)])]
        x=[b[0]*a,b[1]*a,b[2]*c,b[3]*c,b[4]*a,b[5]*a]
        t=r.choice([0,0,r.uniform(0,.5)]); ax=rdir(); cc,s=math.cos(t),math.sin(t)
        R=[add(sc(e,cc),sc(cross(ax,e),s),sc(ax,dot(ax,e)*(1-cc))) for e in ((1,0,0),(0,1,0),(0,0,1))] if t else [(1,0,0),(0,1,0),(0,0,1)]
        if t and max(a,c)/min(a,c)>3: t=0;R=[(1,0,0),(0,1,0),(0,0,1)]
        # the overlap by rule over the unit ball, where it is not turned
        VI=None
        if not t:
            def area(y):
                R2=1-y*y
                if R2<=0: return 0
                R1=math.sqrt(R2)
                P=[(b[0],b[4]),(b[1],b[4]),(b[1],b[5]),(b[0],b[5])]
                return sum(seg(P[j],P[(j+1)%4],R1) for j in range(4))
            lo,hi=max(-1,b[2]),min(1,b[3]); br={lo,hi}
            for q in [abs(b[0]),abs(b[1]),abs(b[4]),abs(b[5])]+[math.hypot(x1,z1) for x1 in b[:2] for z1 in b[4:]]:
                if q<1:
                    for sg in(1,-1):
                        y=sg*math.sqrt(1-q*q)
                        if lo<y<hi: br.add(y)
            br=sorted(br); VI=0
            for l,u_ in zip(br,br[1:]):
                m_=(l+u_)/2
                VI+=quad(lambda w: area(l+w*w)*2*w,0,math.sqrt(m_-l),4)+quad(lambda w: area(u_-w*w)*2*w,0,math.sqrt(u_-m_),4)
            VI*=vol
        prog=f"{pre} {tail} brick "+" ".join(repr(float(q)) for q in x)+f" {mv(R,(0,0,0))} {tail} "+("" if tail else f"mc 30 {-a} {a} {-c} {c} {-a} {a} ")+"ops"
        put(f"m{i}",prog,A=VA,B=(x[1]-x[0])*(x[3]-x[2])*(x[5]-x[4]),I=VI,k=-9999,say=f"a {a:.5g} c {c:.5g} {b} turned {t:.3g} {'moved' if tail else ''}",eps=eps,scale=max(a,c))
    if kind=="recut":
        u1,n1,h1=direction(ac); u2,n2,h2=direction(ac)
        l1=r.choice([r.uniform(-.5,.95),1-lg(1e-6,.1)]); k=r.choice([0,0,.5,-.5,12,-12,-100,None,None,None,None,None])
        l2=None
        if k is None: l2=r.choice([r.uniform(-.5,.95),1-lg(1e-6,.1)]); d2=h2*l2
        else: d2=h2+k*eps
        d1=h1*l1
        if nrm(cross(u1,u2))<1e-3: continue
        def hs(n,d,u):
            e1=unit(cross(n,(0.3,0.5,0.7))); e2=cross(n,e1); q=(a*u[0],c*u[1],a*u[2]); o=add(q,sc(n,d-dot(n,q)))
            return f"brick {-F!r} {F!r} {-F!r} {F!r} 0 {F!r} {mv((e1,e2,n),o)}"
        S=(a,c,a); sn1=tuple(x*y for x,y in zip(S,n1)); sn2=tuple(x*y for x,y in zip(S,n2))
        c1=cap(1-l1); c2=cap(max(0,1-d2/h2)); both=wedge(sn1,d1,sn2,d2) if d2<h2 else 0
        prog=f"{pre} {hs(n1,d1,u1)} sub {tail} {hs(n2,d2,u2)} {tail} ops"
        # where the touch is on what the first cut took, B only touches nothing
        gone=dot(n1,(a*u2[0],c*u2[1],a*u2[2]))>d1
        put(f"q{i}",prog,A=VA-c1*vol,B=4*F**3,I=(c2-both)*vol,k=-9999,say=f"a {a:.5g} c {c:.5g} l1 {l1:.6g} l2 {l2} k {k} gone {gone} u1 {u1} u2 {u2} {'moved' if tail else ''}",eps=eps,scale=max(a,c))
json.dump(want,open(out,"w"))
