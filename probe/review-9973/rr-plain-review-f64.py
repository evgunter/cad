"""f64 accuracy of the removed spellings against exact rationals/mp, adversarial inputs."""
import random, math
from mpmath import mp, mpf, sqrt as msqrt, atan2 as matan2, pi as mpi
mp.prec=400
random.seed(7)
def dot(a,b): return (a[0]*b[0]+a[1]*b[1])+a[2]*b[2]
def cr(a,b): return [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
def sub(a,b): return [a[i]-b[i] for i in range(3)]
def add(a,b): return [a[i]+b[i] for i in range(3)]
def sc(a,s): return [x*s for x in a]
def norm(a): return math.sqrt(dot(a,a))
def M(a): return [mpf(x) for x in a]
def mnorm(a): return msqrt(dot(a,a))
def unit():
    while 1:
        v=[random.gauss(0,1) for _ in range(3)]
        n=norm(v)
        if n>1e-3: return [x/n for x in v]
def spec():  # axis kinds, incl. axis-aligned and near-aligned
    k=random.randrange(4)
    if k==0: return [[1.,0,0],[0,1.,0],[0,0,1.]][random.randrange(3)]
    if k==1:
        e=10**random.uniform(-16,-2); v=[1.,e*random.gauss(0,1),e*random.gauss(0,1)]; n=norm(v); return [x/n for x in v]
    return unit()
print("== drift: |d_perp| near-parallel; absolute error in units of u=2^-53 (d,a unit to rounding)")
u=2.0**-53
for lo,hi in [(-17,-15),(-15,-12),(-12,-9),(-9,-6),(-6,-3),(-3,0)]:
    ep=[];ec=[];rp=[]
    for _ in range(20000):
        a=spec(); p=unit(); th=10**random.uniform(lo,hi)
        d=add(a,sc(p,th)); n=norm(d); d=[x/n for x in d]
        A,D=M(a),M(d)
        # truth: the part of d across the direction of a (true line distance rate)
        tru=mnorm(cr(D,A))/mnorm(A)
        pl=norm(sub(d,sc(a,dot(d,a)))); c=norm(cr(d,a))
        ep.append(float(abs(mpf(pl)-tru))/u); ec.append(float(abs(mpf(c)-tru))/u)
    ep.sort();ec.sort()
    print(f"theta 1e{lo}..1e{hi}: plain med {ep[10000]:.2f} max {ep[-1]:.2f}; cross med {ec[10000]:.2f} max {ec[-1]:.2f}")
print("== turn: |turn| error (rad) of loop about p, plain vs across; far origin, long thin, off-plane by band")
def turn(loop,p,n,mode,mp_=False):
    t=mpf(0) if mp_ else 0.0
    for i in range(len(loop)):
        a,b=loop[i],loop[(i+1)%len(loop)]
        U,W=sub(a,p),sub(b,p)
        cc=dot(n,cr(U,W)); dd=dot(U,W) if mode=='plain' else dot(cr(n,U),cr(n,W))
        t+= matan2(cc,dd) if mp_ else math.atan2(cc,dd)
    return t
eps=1e-9
for name in ["generic","long thin 1e3 x 1e-6","far 1e6","far 1e6 thin 1e-3","near edge 2e-9","near corner 2e-9", "near edge, verts off plane eps","near corner 2e-9, verts off plane eps","near corner 1.0e-9*8, p off eps"]:
    wp=wa=0; bad=[0,0]; N=6000; diff=0
    for _ in range(N):
        n=spec(); 
        t=unit(); t=sub(t,sc(n,dot(t,n))); q=norm(t)
        if q<1e-2: continue
        e1=[x/q for x in t]; e2=cr(n,e1)
        L,Wd=(1e3,1e-6) if 'long thin' in name else (1.,1e-3) if 'thin' in name else (random.uniform(.5,3),random.uniform(.5,3))
        o=sc(unit(),1e6) if 'far' in name else [0.,0.,0.]
        off=eps if 'off plane' in name or 'p off' in name else 0
        inside=random.random()<.5
        if 'near edge' in name: x,y=random.random()*L,(1 if inside else -1)*2*eps*1.0
        elif 'near corner' in name:
            c=8*eps if '*8' in name else 2*eps
            x,y=(c,c) if inside else (-c,random.choice([c,-c]))
        elif inside: x,y=random.random()*L,random.random()*Wd; 
        else: x,y=random.uniform(-1,0)*L-1e-3,random.random()*Wd
        P=lambda x,y,h:[o[i]+e1[i]*x+e2[i]*y+n[i]*h for i in range(3)]
        lp=[P(X,Y,random.choice([-off,off])) for X,Y in [(0,0),(L,0),(L,Wd),(0,Wd)]]
        p=P(x,y,off if 'p off' in name else 0)
        want=2*math.pi if inside else 0.
        a,b=turn(lp,p,n,'plain'),turn(lp,p,n,'across')
        wp=max(wp,abs(abs(a)-want)); wa=max(wa,abs(abs(b)-want)); diff=max(diff,abs(a-b))
    print(f"{name}: worst | |turn|-want |: plain {wp:.2e} across {wa:.2e} (decision needs < pi); |plain-across| {diff:.1e}")
print("== clearance: segment distance error rel; plain vs across")
def seg(a,b,m):
    d=sub(b,a); l=norm(d); dr=[x/l for x in d]; t=dot(sub(m,a),dr); t=min(max(t,0.),l)
    return norm(sub(sub(m,a),sc(dr,t)))
def mseg(a,b,m):
    a,b,m=M(a),M(b),M(m); d=sub(b,a); l=mnorm(d); dr=[x/l for x in d]; t=dot(sub(m,a),dr); t=min(max(t,mpf(0)),l)
    return mnorm(sub(sub(m,a),sc(dr,t)))
for name,off,far in [("in plane",0,0),("far 1e6",0,1e6),("off plane eps, dist 1e-8",eps,0)]:
    E=[];F=[];ab=0
    for _ in range(20000):
        n=spec(); t=unit(); t=sub(t,sc(n,dot(t,n))); q=norm(t)
        if q<1e-2: continue
        e1=[x/q for x in t]; e2=cr(n,e1); o=sc(unit(),far)
        P=lambda x,y,h:[o[i]+e1[i]*x+e2[i]*y+n[i]*h for i in range(3)]
        g=10**random.uniform(-9,0) if not off else 1e-8
        a,b,m=P(0,0,off),P(random.uniform(.1,5),0,-off),P(random.uniform(-1,5),g,off)
        tr=mseg(a,b,m); x=seg(a,b,m); z=[0.,0.,0.]
        y=seg(z,cr(n,sub(b,a)),cr(n,sub(m,a)))
        E.append(float(abs(x-tr)/tr)/u);F.append(float(abs(y-tr)/tr)/u); ab=max(ab,float(abs(mpf(x)-mpf(y))))
    E.sort();F.sort();k=len(E)//2
    print(f"{name}: plain med {E[k]:.2f}u max {E[-1]:.3g}u; across med {F[k]:.2f}u max {F[-1]:.3g}u; |plain-across| max {ab:.2e} m")
