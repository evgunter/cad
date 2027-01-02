"""Rods cut aslant, cones, balls and lenses, each against a plane face that holds
the tangent of its rim at a vertex; and a second rod, a cone, a brick there."""
import sys,json,math,random
from vol import *
kind,seed,N,eps,out=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]),float(sys.argv[4]),sys.argv[5]
r=random.Random(seed); want={}
lg=lambda a,b: math.exp(r.uniform(math.log(a),math.log(b)))
mv=lambda cols,t: "mv "+" ".join(repr(float(x)) for c in cols for x in c)+" "+" ".join(repr(float(x)) for x in t)
def rdir():
    while 1:
        v=tuple(r.gauss(0,1) for _ in range(3))
        if nrm(v)>1e-3: return unit(v)
def frame(n,x):
    x=unit(add(x,sc(n,-dot(x,n)))); return (x,cross(n,x),n)
def disc(f,R,breaks):
    """the disc's integral of f(x,y), piecewise linear along x with these breaks at y"""
    def row(y):
        w=math.sqrt(max(0,R*R-y*y)); xs=sorted([-w,w]+[b for b in breaks(y) if -w<b<w]); s=0
        for a,b in zip(xs,xs[1:]):
            m=(a+b)/2; s+=(b-a)*f(m,y)
        return s
    return quad(lambda t: row(R*math.sin(t))*R*math.cos(t),-PI/2,PI/2,60)
def put(l,prog,**w): print(l,"|",prog); want[l]=w
def spin(ax,th,v):
    c,s=math.cos(th),math.sin(th); return add(sc(v,c),sc(cross(ax,v),s),sc(ax,dot(ax,v)*(1-c)))
for i in range(N):
    if kind=="rod":
        R=r.choice([.05,.05,1,lg(1e-2,2)]); ratio=r.choice([2,5,25,40,80,lg(1.2,100)]); cs=1/ratio; sn=math.sqrt(1-cs*cs)
        D=6*R*ratio; mid=D/2; az=r.choice([0,PI/2,r.uniform(0,2*PI)])
        # two half arcs, their vertices at azimuth 0 and pi; the cut leans to az
        m=(-sn*math.cos(az),-sn*math.sin(az),cs)
        P=(R,0,0); z=mid-(m[0]*R)/m[2]; p=(R,0,z)
        tang=unit(cross((1,0,0),m))
        lean=r.choice([r.uniform(0,2*PI),lg(1e-6,1)*r.choice([1,-1]),PI/2+lg(1e-6,1)*r.choice([1,-1]),PI/2])
        up=unit(add(sc(m,math.cos(lean)),sc(cross(tang,m),math.sin(lean))))
        k=r.choice([0,0,0,0,1,2,3,5,8,12,15,20,-1,-2,-5,-12,-20]); o=add(p,sc(up,k*eps))
        F=1.3*D
        prog=f"prism 0 {D!r} 2 {-R!r} 0 1 {R!r} 0 1 split 0 0 {mid!r} {m[0]!r} {m[1]!r} {m[2]!r} below brick {-F!r} {F!r} {-F!r} {F!r} 0 {F!r} {mv(frame(up,tang),o)}"
        # the piece: 0 <= z <= z1(x,y); taken: up.(q-o)>=0
        z1=lambda x,y: mid-(m[0]*x+m[1]*y)/m[2]
        c0=dot(up,o)
        def take(x,y):
            t=z1(x,y)
            if abs(up[2])<1e-15: return t if up[0]*x+up[1]*y>=c0 else 0
            z2=(c0-up[0]*x-up[1]*y)/up[2]
            return max(0,t-max(0,z2)) if up[2]>0 else max(0,min(t,z2))
        def br(y):
            b=[]
            if abs(up[2])>1e-15:
                # z2=0 and z2=z1
                if up[0]: b.append((c0-up[1]*y)/up[0])
                den=-up[0]/up[2]+m[0]/m[2]
                if den: b.append((mid-m[1]*y/m[2]-(c0-up[1]*y)/up[2])/den)
            elif up[0]: b.append((c0-up[1]*y)/up[0])
            return b
        VI=disc(take,R,br); VA=disc(lambda x,y: z1(x,y),R,lambda y: [])
        put(f"r{i}",prog+" ops",A=VA,B=4*F**3,I=VI,k=-9999,say=f"R {R:.4g} ratio {ratio:.4g} az {az:.3g} lean {lean:.5g} k {k}",eps=eps,loose=2e-7)
    else:
        # X turned about y, its seam at azimuth 0 (and for a prism of two arcs, z up): cut through a point p of
        # the seam by a plane, and then a second body whose own face holds the rim's tangent at p
        X=r.choice(["cone","cone","ball","lens","bored","cyl","ring"])
        ratio=r.choice([1.2,3,10,30,60]); lean0=math.atan(ratio)*r.choice([1,1,r.random()])
        if X=="cone":
            r1,r2,h=r.uniform(.3,1.5),r.choice([0,r.uniform(.05,1.4)]),r.uniform(.5,6); t=r.uniform(.25,.75)
            p=(r1+(r2-r1)*t,h*t,0); ns=unit((h,r1-r2,0)); pts=[(0,0),(r1,0)]+([(r2,h)] if r2 else [])+[(0,h)]; prog=f"rev {len(pts)} "+" ".join(f"{x!r} {y!r} 0" for x,y in pts); big=(2,7)
        elif X=="cyl":
            r1=r.choice([.05,1]); h=3*r1*ratio+1; t=.5; p=(r1,h/2,0); ns=(1,0,0); prog=f"rev 4 0 0 0 {r1!r} 0 0 {r1!r} {h!r} 0 0 {h!r} 0"
        elif X=="bored":
            r1,h=1,8; b=r.uniform(.2,.8); p=(1,4,0); ns=(1,0,0); prog=f"rev 4 {b!r} 0 0 1 0 0 1 {h} 0 {b!r} {h} 0"
        elif X=="ball":
            q=r.uniform(-1.2,1.2); p=(math.cos(q),math.sin(q),0); ns=p; prog="ball 1"
        elif X=="lens":
            # an arc from (0,-s) through to (0,s) bulging to +x
            s=r.uniform(.5,1.5); b=r.uniform(.1,.9); prog=f"rev 2 0 {-s!r} {b!r} 0 {s!r} 0"
            rho=s*(1+b*b)/(2*b); cx=s*(1-b*b)/(2*b)*-1; half=2*math.atan(b); q=r.uniform(-.7,.7)*half; p=(cx+rho*math.cos(q),rho*math.sin(q),0); ns=(math.cos(q),math.sin(q),0)
        else:
            # a ring of tube .5 about 2
            q=r.uniform(-1,1); p=(2+.5*math.cos(q),.5*math.sin(q),0); ns=(math.cos(q),math.sin(q),0); prog="rev 2 2 -0.5 1 2 0.5 1"
        # the cut's normal: lean0 off the axis, toward a turn about it
        th=r.choice([0,PI/2,r.uniform(0,2*PI)]); m=(math.sin(lean0)*math.cos(th),math.cos(lean0),math.sin(lean0)*math.sin(th))
        if r.random()<.5: m=sc(m,-1)
        tang=cross(ns,m)
        if nrm(tang)<1e-6: continue
        tang=unit(tang)
        F=9*max(1,nrm(p))
        prog+=f" split {p[0]!r} {p[1]!r} {p[2]!r} {m[0]!r} {m[1]!r} {m[2]!r} {r.choice(['above','below'])}"
        lean=r.choice([r.uniform(0,2*PI),lg(1e-5,1)*r.choice([1,-1]),PI/2]); up=unit(add(sc(m,math.cos(lean)),sc(cross(tang,m),math.sin(lean))))
        k=r.choice([0,0,0,0,0,1,-1,3,-3,8,-8,15,-15]); o=add(p,sc(up,k*eps)); fr=frame(up,tang)
        Y=r.choice(["brick","brick","brick","rod","rod2","cone2"])
        if Y=="brick":
            a,b=r.choice([F,r.uniform(.2,2)]),r.choice([F,r.uniform(.2,2)]); second=f"brick {-a!r} {F!r} {-b!r} {F!r} 0 {F!r} {mv(fr,o)}"
        elif Y=="rod":
            R2=r.uniform(.3,2); dx,dy=r.uniform(-.8,.8)*R2,r.uniform(-.5,.5)*R2
            second=f"prism 0 3 2 {-R2!r} 0 1 {R2!r} 0 1 {mv(fr,add(o,sc(fr[0],dx),sc(fr[1],dy)))}"
        elif Y=="rod2":
            # a rod whose own long elliptic rim stands on the plane, with its vertex at p
            R2=r.choice([.05,.3,1]); q2=r.choice([2,10,40]); c2=1/q2; s2=math.sqrt(1-c2*c2); H=6*R2*q2; az=r.choice([0,PI/2,1.1]); mm=(-s2*math.cos(az),-s2*math.sin(az),c2)
            v=(R2,0,H/2-mm[0]*R2/mm[2]); tt=unit(cross((1,0,0),mm)); f2=(tt,cross(mm,tt),mm)
            # take the rod's rim frame onto (fr), turned half about in the plane
            sg=r.choice([1,-1]); f3=(sc(fr[0],sg),sc(fr[1],sg),fr[2])
            col=[add(*[sc(f3[j],f2[j][c]) for j in range(3)]) for c in range(3)]
            tr=add(o,*[sc(col[c],-v[c]) for c in range(3)])
            second=f"prism 0 {H!r} 2 {-R2!r} 0 1 {R2!r} 0 1 split 0 0 {H/2!r} {mm[0]!r} {mm[1]!r} {mm[2]!r} above {mv(col,tr)}"
        else:
            R2=r.uniform(.3,1.5); f2=(fr[0],fr[2],sc(fr[1],-1)); second=f"rev 3 0 0 0 {R2!r} 0 0 0 {r.uniform(.5,3)!r} 0 {mv(f2,add(o,sc(fr[0],r.uniform(-.7,.7)*R2)))}"
        w=r.choice([.3,1.]); mc="mc 24 "+" ".join(f"{p[j]-w!r} {p[j]+w!r}" for j in range(3))
        put(f"x{i}",f"{prog} {second} {mc} ops",A=0,B=0,I=None,k=-9999,say=f"{X} {Y} cut {lean0:.3g} turn {th:.3g} lean {lean:.4g} k {k}",eps=eps)
json.dump(want,open(out,"w"))
