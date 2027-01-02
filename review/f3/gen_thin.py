"""A thin disc whose wall a brick's corner stands on, its edge going down the normal; and a sphere touched where an egg is."""
import sys,json,math,random
from vol import *
kind,seed,N,eps,out=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]),float(sys.argv[4]),sys.argv[5]
r=random.Random(seed); lg=lambda a,b: math.exp(r.uniform(math.log(a),math.log(b))); want={}
mv=lambda cols,t: "mv "+" ".join(repr(float(x)) for c in cols for x in c)+" "+" ".join(repr(float(x)) for x in t)
def rdir():
    while 1:
        v=tuple(r.gauss(0,1) for _ in range(3))
        if nrm(v)>1e-3: return unit(v)
for i in range(N):
    if kind=="thin":
        c=lg(15,200)*eps; a=c*lg(10,100); v=lg(.05,1.2); az=r.uniform(.3,2.8)
        p=(a*math.cos(v)*math.cos(az),c*math.sin(v),a*math.cos(v)*math.sin(az)); n=unit((p[0]/a/a,p[1]/c/c,p[2]/a/a))
        # the brick's corner at p, its body below: every edge inward or along the wall, the corner turned about the normal
        t=unit(cross(n,rdir())); tilt=r.choice([.2,.5,.9]); 
        f=unit(add(sc(n,-1),sc(t,tilt))); g=unit(add(cross(f,t),sc(n,-tilt*.5))); g=unit(add(g,sc(f,-dot(g,f)))); h=cross(f,g); L=3*a
        w=[1.3*max(4*c,.05*a)]*3; w[1]=1.2*c
        print(f"z{i} | egg {a!r} {c!r} brick 0 {L!r} 0 {L!r} 0 {L!r} {mv((f,g,h),p)} mc 60 "+" ".join(f"{p[j]-w[j]!r} {p[j]+w[j]!r}" for j in range(3))+" ops")
        want[f"z{i}"]=dict(A=4*PI/3*a*a*c,B=L**3,I=None,k=-9999,say=f"c/eps {c/eps:.4g} a/c {a/c:.4g} v {v:.3g} h/eps {p[1]/eps:.3g} tilt {tilt}",eps=eps,scale=a)
    elif kind=="pierce":
        c=lg(12,300)*eps; a=c*lg(3,100); S=(a,c,a); v=lg(.05,1.2); az=r.uniform(.3,2.8); d=r.choice([0,r.uniform(0,.9)])
        q=(math.cos(v)*math.cos(az),math.sin(v),math.cos(v)*math.sin(az)); p=(a*q[0],c*q[1]*(1-d),a*q[2]); n=unit((q[0]/a,q[1]/c,q[2]/a))
        # the brick's edge goes down through the disc near the normal
        e=unit(add(n,sc(rdir(),r.choice([0,.1,.5,2])))); n1=unit(cross(e,rdir())); n2=cross(e,n1); F=3*a
        I=wedge(tuple(x*y for x,y in zip(S,n1)),dot(n1,p),tuple(x*y for x,y in zip(S,n2)),dot(n2,p))*a*a*c
        print(f"p{i} | egg {a!r} {c!r} brick 0 {F!r} 0 {F!r} {-F!r} {F!r} {mv((n1,n2,e),p)} ops")
        want[f"p{i}"]=dict(A=4*PI/3*a*a*c,B=2*F**3,I=I,k=-9999,say=f"c/eps {c/eps:.4g} a/c {a/c:.4g} v {v:.3g} half thickness/eps {c*math.sin(v)/eps:.3g}",eps=eps,scale=a,half=c*math.sin(v)/eps)
    else:
        R=lg(1e-2,100); n=rdir(); k=r.choice([0,0,.5,-.5,12]); o=sc(n,R+k*eps); e1=unit(cross(n,rdir())); e2=cross(n,e1); F=3*R; side=r.choice([F,F,F,lg(1e-6,1)*R])
        print(f"b{i} | ball {R!r} brick {-side!r} {F!r} {-F!r} {F!r} 0 {F!r} {mv((e1,e2,n),o)} ops")
        want[f"b{i}"]=dict(A=4*PI/3*R**3,B=(side+F)*2*F*F,I=0,k=k,say=f"R {R:.4g} k {k} side {side/R:.3g}",eps=eps,scale=R)
json.dump(want,open(out,"w"))
