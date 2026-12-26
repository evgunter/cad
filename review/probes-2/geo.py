import math, random, subprocess, sys, collections
from mpmath import mp, mpf, sqrt, atan2, cos, sin, pi, hypot
mp.dps=50
S='/tmp/j4'
def rep(xs): return ' '.join(repr(float(x)) for x in xs)
def line(a,b): return ('L',a[0],a[1],b[0],b[1])
def arc(a,b,c,r,sw): return ('A',a[0],a[1],b[0],b[1],c[0],c[1],r,sw)
def ell(c,p,q,tilt,t0,t1,a=None,b=None):
    s=('E',0,0,0,0,c[0],c[1],p,q,tilt,t0,t1)
    P=lambda t:tuple(float(v) for v in pt(s,t))
    a=a or P(t0); b=b or P(t1)
    return ('E',a[0],a[1],b[0],b[1],c[0],c[1],p,q,tilt,t0,t1)
def text(s): return s[0]+' '+rep(s[1:])
def pt(s,t):
    "exact point of the stored carrier at the kernel's parameter"
    t=mpf(t)
    if s[0]=='L':
        a=(mpf(s[1]),mpf(s[2])); d=(mpf(s[3])-a[0],mpf(s[4])-a[1]); n=hypot(*d)
        return (a[0]+d[0]/n*t,a[1]+d[1]/n*t)
    if s[0]=='A':
        c=(mpf(s[5]),mpf(s[6])); u=(mpf(s[1])-c[0],mpf(s[2])-c[1]); n=hypot(*u); u=(u[0]/n,u[1]/n)
        g=1 if s[8]>0 else -1; r=mpf(s[7])
        return (c[0]+r*(u[0]*cos(t)-g*u[1]*sin(t)), c[1]+r*(u[1]*cos(t)+g*u[0]*sin(t)))
    c=(mpf(s[5]),mpf(s[6])); p,q,T=mpf(s[7]),mpf(s[8]),mpf(s[9])
    u,v=p*cos(t),q*sin(t)
    return (c[0]+u*cos(T)-v*sin(T), c[1]+u*sin(T)+v*cos(T))
def rng(s):
    if s[0]=='L': return (mpf(0),hypot(mpf(s[3])-mpf(s[1]),mpf(s[4])-mpf(s[2])))
    if s[0]=='A': return (mpf(0),abs(mpf(s[8])))
    return (mpf(s[10]),mpf(s[11]))
def par(s,p):
    if s[0]=='L':
        a=(mpf(s[1]),mpf(s[2])); d=(mpf(s[3])-a[0],mpf(s[4])-a[1]); n=hypot(*d)
        return ((p[0]-a[0])*d[0]+(p[1]-a[1])*d[1])/n
    if s[0]=='A':
        c=(mpf(s[5]),mpf(s[6])); u=(mpf(s[1])-c[0],mpf(s[2])-c[1]); w=(p[0]-c[0],p[1]-c[1])
        g=1 if s[8]>0 else -1
        t=g*atan2(u[0]*w[1]-u[1]*w[0],u[0]*w[0]+u[1]*w[1])
        lo,hi=0,abs(mpf(s[8])); 
        m=(lo+hi)/2
        return t+2*pi*mp.nint((m-t)/(2*pi))
    c=(mpf(s[5]),mpf(s[6])); T=mpf(s[9]); w=(p[0]-c[0],p[1]-c[1])
    t=atan2((w[1]*cos(T)-w[0]*sin(T))/mpf(s[8]),(w[0]*cos(T)+w[1]*sin(T))/mpf(s[7]))
    m=(mpf(s[10])+mpf(s[11]))/2
    return t+2*pi*mp.nint((m-t)/(2*pi))
def off(s,p):
    "signed distance (first order for an ellipse) of p from s's carrier"
    if s[0]=='L':
        a=(mpf(s[1]),mpf(s[2])); d=(mpf(s[3])-a[0],mpf(s[4])-a[1]); n=hypot(*d)
        return (d[0]*(p[1]-a[1])-d[1]*(p[0]-a[0]))/n
    if s[0]=='A': return hypot(p[0]-mpf(s[5]),p[1]-mpf(s[6]))-mpf(s[7])
    c=(mpf(s[5]),mpf(s[6])); T=mpf(s[9]); w=(p[0]-c[0],p[1]-c[1]); P,Q=mpf(s[7]),mpf(s[8])
    x,y=w[0]*cos(T)+w[1]*sin(T),w[1]*cos(T)-w[0]*sin(T)
    return ((x/P)**2+(y/Q)**2-1)/(2*hypot(x/P**2,y/Q**2))
def crossings(a,b):
    "exact crossings of the two carriers, for lines and circles"
    if a[0]!='L' and b[0]=='L': return crossings(b,a)
    if a[0]=='L':
        o=(mpf(a[1]),mpf(a[2])); d=(mpf(a[3])-o[0],mpf(a[4])-o[1]); n=hypot(*d); d=(d[0]/n,d[1]/n)
        if b[0]=='L':
            q=(mpf(b[1]),mpf(b[2])); e=(mpf(b[3])-q[0],mpf(b[4])-q[1]); k=d[0]*e[1]-d[1]*e[0]
            if k==0: return []
            t=((q[0]-o[0])*e[1]-(q[1]-o[1])*e[0])/k
            return [(o[0]+t*d[0],o[1]+t*d[1])]
        w=(mpf(b[5])-o[0],mpf(b[6])-o[1]); t=w[0]*d[0]+w[1]*d[1]; h=w[1]*d[0]-w[0]*d[1]; k=mpf(b[7])**2-h*h
        if k<0: return []
        k=sqrt(k); return [(o[0]+x*d[0],o[1]+x*d[1]) for x in (t-k,t+k)]
    c,e=(mpf(a[5]),mpf(a[6])),(mpf(b[5]),mpf(b[6])); r,q=mpf(a[7]),mpf(b[7]); w=(e[0]-c[0],e[1]-c[1]); D=hypot(*w)
    if D==0: return []
    x=(D*D+r*r-q*q)/(2*D); k=r*r-x*x
    if k<0: return []
    k=sqrt(k); u=(w[0]/D,w[1]/D)
    return [(c[0]+x*u[0]-s*k*u[1],c[1]+x*u[1]+s*k*u[0]) for s in (1,-1)]
def judge(a,b,V):
    "crossings on both spans: [(distance from V, deepest between V and it along b, height at the far end past it)]"
    out=[]
    for x in crossings(a,b):
        ta,tb=par(a,x),par(b,x); (a0,a1),(b0,b1)=rng(a),rng(b)
        if a0<=ta<=a1 and b0<=tb<=b1:
            tv=par(b,V); deep=max(abs(off(a,pt(b,tv+(tb-tv)*k/16))) for k in range(17))
            # how far they part past the crossing, while both last
            far=0; end=b1 if tb>tv else b0
            for k in range(1,33):
                t=tb+(end-tb)*mpf(k)/32; p=pt(b,t); s=par(a,p)
                if a0<=s<=a1: far=max(far,abs(off(a,p)))
            out.append((hypot(x[0]-V[0],x[1]-V[1]),deep,far))
    return out
def ask(cases,which='head',lane='f',mode='plane'):
    "cases: (eps,k,share,a,b)"
    t='\n'.join(f"{e!r} {k!r} {lane} {mode} {sh or '-'} {text(a)} {text(b)}" for e,k,sh,a,b in cases)
    r=subprocess.run([f'{S}/tp-{which}/release/reader-{which}'],input=t,capture_output=True,text=True)
    o=r.stdout.split('\n')[:-1]; assert len(o)==len(cases),(len(o),len(cases),r.stderr[-500:]); return o
def excused(s,share):
    if s[0]!='P': return False
    _,p,j=s.split('|')
    if j: return False
    W={'0':'start','1':'stop'}; ok={(W[x[0]],W[x[1]]) for x in share.split(',')}
    return all(tuple(m.split(',')[2:4]) in ok for m in p.split(';') if m)
def lu(r,a,b): return math.exp(r.uniform(math.log(a),math.log(b)))
def circ3(V,X,r,side):
    "circle of radius r through V and X, centre left (side>0) of V->X; f64"
    V=(mpf(V[0]),mpf(V[1])); d=(mpf(X[0])-V[0],mpf(X[1])-V[1]); n=hypot(*d); h=sqrt(mpf(r)**2-(n/2)**2)
    return (float(V[0]+d[0]/2-side*d[1]/n*h),float(V[1]+d[1]/2+side*d[0]/n*h))
