"""Oracle of a spheroid face's area and flux, and of their rates.

Reads no kernel code. The face is the image, under y -> C + R diag(a,a,p) y,
of a region of the unit sphere whose edges lie on planes n.y = d, each edge
running counterclockwise about its own n.

  solid angle  Gauss-Bonnet on the unit sphere
  flux/origin  a^2 p * (solid angle) + C . (1/2 loop integral of x cross dx)
  area         a^2 (M * (solid angle) - sum of the integrals of
               (W(s) - M s)/(1 - s^2) * (y cross y').z dt)

Each is evaluated at 45 digits; a rate is a central difference at 1e-12 of
the whole face re-made at the moved parameters.
"""
import sys
from mpmath import mp, mpf, sqrt, sin, cos, asin, asinh, atan2, pi, matrix
mp.dps = 45

def gauss(n):
    xs=[]
    for i in range(n):
        x=cos(pi*(i+mpf(3)/4)/(n+mpf(1)/2))
        for _ in range(100):
            p0,p1=mpf(1),x
            for k in range(2,n+1): p0,p1=p1,((2*k-1)*x*p1-(k-1)*p0)/k
            dp=n*(x*p1-p0)/(x*x-1); dx=p1/dp; x-=dx
            if abs(dx)<mpf(10)**(-mp.dps+3): break
        xs.append((x,2/((1-x*x)*dp*dp)))
    return xs
RULE=gauss(24)

def dot(a,b): return a[0]*b[0]+a[1]*b[1]+a[2]*b[2]
def cross(a,b): return (a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0])
def add(*v): return tuple(sum(c) for c in zip(*v))
def mul(a,s): return tuple(c*s for c in a)

def W(k,s):
    "antiderivative of sqrt(k^2 (1-s^2) + s^2) from 0"
    k2=k*k; q=1-k2
    if q==0: return s
    w=sqrt(k2+q*s*s)
    e=sqrt(abs(q))
    t=asinh(e*s/k) if q>0 else asin(e*s/k)
    return (s*w+k2*t/e)/2

def integrate(f,t0,t1):
    def panel(a,b):
        h=(b-a)/2; m=(a+b)/2
        return h*sum(w*f(m+h*x) for x,w in RULE)
    total=mpf(0); n=8
    stack=[(t0+(t1-t0)*i/n,t0+(t1-t0)*(i+1)/n) for i in range(n)]
    stack=[(a,b,panel(a,b)) for a,b in stack]
    tol=mpf(10)**(-34)
    while stack:
        a,b,v=stack.pop(); m=(a+b)/2
        l,r=panel(a,m),panel(m,b)
        if abs(l+r-v)<tol or b-a<mpf(10)**-12: total+=l+r
        else: stack+= [(a,m,l),(m,b,r)]
    return total

class Face: pass

def parse(path):
    it=iter(open(path).read().split()); out=[]
    for tok in it:
        assert tok=='face'
        f=Face(); f.name=next(it); f.against=next(it)=='1'; f.w=float(next(it))
        n=lambda:(mpf(float(next(it))),mpf(float(next(it))))
        f.c=[n(),n(),n()]; f.th,f.ph,f.a,f.p=n(),n(),n(),n()
        f.loops=[]
        for _ in range(int(next(it))):
            l=[]
            for _ in range(int(next(it))):
                lean,about,d=n(),n(),n(); rnd=next(it); corner=next(it); split=n(); next(it)
                l.append((lean,about,d,corner,split))
            f.loops.append(l)
        out.append(f)
    return out

def measure(f,s):
    "area and flux about the origin at the parameter s"
    at=lambda n:n[0]+s*n[1]
    C=tuple(at(c) for c in f.c); th,ph,a,p=at(f.th),at(f.ph),at(f.a),at(f.p)
    K=(sin(th)*cos(ph),sin(th)*sin(ph),cos(th))
    X=(cos(th)*cos(ph),cos(th)*sin(ph),-sin(th)); Y=(-sin(ph),cos(ph),mpf(0))
    k=p/a; M=W(k,mpf(1))
    omega=2*pi*(2-len(f.loops)); form=mpf(0); va=(mpf(0),)*3
    S=lambda q:add(mul(X,a*q[0]),mul(Y,a*q[1]),mul(K,p*q[2]))
    for l in f.loops:
        N=len(l); P=[]
        for lean,about,d,corner,split in l:
            lean,about,d=at(lean),at(about),at(d)
            n=(sin(lean)*cos(about),sin(lean)*sin(about),cos(lean))
            u=(-sin(about),cos(about),mpf(0))
            P.append((n,u,cross(n,u),d,sqrt(1-d*d)))
        def corner(i):
            n,u,v,d,r=P[i]; kind=l[i][3]
            if kind=='s':
                t=at(l[i][4]); return add(mul(n,d),mul(u,r*cos(t)),mul(v,r*sin(t)))
            m,_,_,e,_=P[(i+1)%N]; c=cross(n,m); less=dot(c,c); g=dot(n,m)
            foot=add(mul(n,(d-e*g)/less),mul(m,(e-d*g)/less))
            h=sqrt((1-dot(foot,foot))/less)
            return add(foot,mul(c,-h if kind=='r' else h))
        cs=[corner(i) for i in range(N)] if N>1 else None
        for i in range(N):
            n,u,v,d,r=P[i]
            if N==1: t0,t1=mpf(0),2*pi
            else:
                ang=lambda q:atan2(dot(q,v),dot(q,u))
                t0,t1=ang(cs[i-1]),ang(cs[i])
                if t1<t0: t1+=2*pi
                # turn at the corner after this edge
                m=P[(i+1)%N][0]; q=cs[i]; a1,a2=cross(n,q),cross(m,q)
                if l[i][3]!='s': omega-=atan2(dot(cross(a1,a2),q),dot(a1,a2))
            omega-=d*(t1-t0)
            def w(t):
                c,z=cos(t),sin(t)
                y=add(mul(n,d),mul(u,r*c),mul(v,r*z)); dy=add(mul(v,r*c),mul(u,-r*z))
                h=y[2]; g=y[0]*y[0]+y[1]*y[1]
                return (W(k,h)-M*h)/g*(y[0]*dy[1]-y[1]*dy[0])
            form+=integrate(w,t0,t1)
            # half the integral of x cross dx, x = c0 + U cos + V sin
            c0,U,V=add(C,S(mul(n,d))),S(mul(u,r)),S(mul(v,r))
            dc,ds=cos(t1)-cos(t0),sin(t1)-sin(t0)
            part=add(mul(cross(c0,U),dc),mul(cross(c0,V),ds),mul(cross(U,V),t1-t0))
            va=add(va,mul(part,mpf(1)/2))
    area=a*a*(M*omega-form)
    flux=a*a*p*omega+dot(C,va)
    return area,(-flux if f.against else flux)

def rates(f,s=mpf(0)):
    h=mpf(10)**-12
    u,v=measure(f,s+h),measure(f,s-h)
    return [(x-y)/(2*h) for x,y in zip(u,v)]
