"""Second reading: corners of line, circle, ellipse in every pair, the vertex on both carriers or up to
0.95 eps off either; every excused one judged by exact roots (a trig quartic at 50 digits).
args: seed n lane eps"""
from geo import *
import cmath, pickle
def implicit(s):
    "x,y -> signed residual polynomial coefficients: value = A.x^2+... as (cxx,cxy,cyy,cx,cy,c0)"
    if s[0]=='L':
        a=(mpf(s[1]),mpf(s[2])); d=(mpf(s[3])-a[0],mpf(s[4])-a[1]); n=hypot(*d); u=(-d[1]/n,d[0]/n)
        return (0,0,0,u[0],u[1],-(u[0]*a[0]+u[1]*a[1]))
    c=(mpf(s[5]),mpf(s[6]))
    if s[0]=='A': A,B,C=mpf(1),mpf(0),mpf(1); k=-mpf(s[7])**2
    else:
        P,Q,T=mpf(s[7]),mpf(s[8]),mpf(s[9]); e=(cos(T),sin(T)); f=(-e[1],e[0])
        A=e[0]**2/P**2+f[0]**2/Q**2; C=e[1]**2/P**2+f[1]**2/Q**2; B=2*(e[0]*e[1]/P**2+f[0]*f[1]/Q**2); k=mpf(-1)
    return (A,B,C,-2*A*c[0]-B*c[1],-2*C*c[1]-B*c[0],A*c[0]**2+B*c[0]*c[1]+C*c[1]**2+k)
def frame(s):
    "s's carrier as c + u cos t + v sin t (or p + d t)"
    if s[0]=='L':
        a=(mpf(s[1]),mpf(s[2])); d=(mpf(s[3])-a[0],mpf(s[4])-a[1]); n=hypot(*d); return a,(d[0]/n,d[1]/n),None
    c=(mpf(s[5]),mpf(s[6]))
    if s[0]=='A':
        w=(mpf(s[1])-c[0],mpf(s[2])-c[1]); n=hypot(*w); r=mpf(s[7]); u=(w[0]/n*r,w[1]/n*r); g=1 if s[8]>0 else -1
        return c,u,(-g*u[1],g*u[0])
    P,Q,T=mpf(s[7]),mpf(s[8]),mpf(s[9]); return c,(P*cos(T),P*sin(T)),(-Q*sin(T),Q*cos(T))
def roots(a,b):
    "parameters on b's carrier where it crosses a's, exact"
    cxx,cxy,cyy,cx,cy,c0=implicit(a); o,u,v=frame(b)
    q=lambda p,r: cxx*p[0]*r[0]+cxy*(p[0]*r[1]+p[1]*r[0])/2+cyy*p[1]*r[1]
    l=lambda p: cx*p[0]+cy*p[1]
    K=q(o,o)+l(o)+c0; U=2*q(o,u)+l(u)
    if v is None:
        A=q(u,u)
        if A==0: return [] if U==0 else [-K/U]
        D=U*U-4*A*K
        if D<0: return []
        D=sqrt(D); return sorted([(-U-D)/(2*A),(-U+D)/(2*A)])
    V=2*q(o,v)+l(v); uu,uv,vv=q(u,u),2*q(u,v),q(v,v)
    # K + (uu+vv)/2 + U cos + V sin + (uu-vv)/2 cos2 + uv/2 sin2
    a0=K+(uu+vv)/2; a2=(uu-vv)/2; b2=uv/2; j=mp.mpc(0,1)
    big=max(abs(a0),abs(U),abs(V),1e-300)
    if max(abs(a2),abs(b2))<=big*mpf(10)**-40: # first harmonic
        h=hypot(U,V)
        if h==0 or abs(a0)>h: return []
        m=atan2(V,U); w=mp.acos(-a0/h); return [m-w,m+w]
    co=[(a2-j*b2)/2,(U-j*V)/2,a0,(U+j*V)/2,(a2+j*b2)/2]
    z=mp.polyroots(co,maxsteps=400,extraprec=400)
    return sorted(mp.arg(x) for x in z if abs(abs(x)-1)<mpf(10)**-18)
def seconds(a,b,V):
    "crossings held by both spans: (distance from V, depth of b off a between, depth past it), nearest first"
    out=[]; (a0,a1),(b0,b1)=rng(a),rng(b); tv=par(b,V)
    if b[0]!='L': tv=b0 if abs(tv-b0)<abs(tv-b1) else b1
    for t in roots(a,b):
        if b[0]!='L': m=(b0+b1)/2; t+=2*pi*mp.nint((m-t)/(2*pi))
        if not b0<=t<=b1: continue
        x=pt(b,t); s=par(a,x)
        if not a0<=s<=a1: continue
        deep=max(abs(off(a,pt(b,tv+(t-tv)*mpf(k)/16))) for k in range(17)); far=mpf(0); end=b1 if t>tv or tv==b0 else b0
        for k in range(1,33):
            p=pt(b,t+(end-t)*mpf(k)/32); s=par(a,p)
            if a0<=s<=a1: far=max(far,abs(off(a,p)))
        out.append((float(hypot(x[0]-V[0],x[1]-V[1])),float(deep),float(far)))
    return sorted(out)
def corner(R,eps,kinds):
    "host ends at V, leg starts there"
    r=lu(R,.05,20.); h=R.uniform(0,2*math.pi); u=(math.cos(h),math.sin(h)); far=R.choice([0,0,0,1.,30.])
    V=(R.uniform(-1,1)*far,R.uniform(-1,1)*far)
    open_=math.sqrt(2*eps/r); turn=R.choice([1,-1])*(min(lu(R,1e-4,1e4)*open_,1.2) if R.random()<.85 else 0.)
    back=-1 if R.random()<.8 else 1
    oh=R.choice([0,1])*R.choice([1,-1])*lu(R,.01,.95)*eps; ol=R.choice([0,0,1])*R.choice([1,-1])*lu(R,.01,.95)*eps
    # leg heads at angle turn off +-u; signed bend about V
    kap=lambda:R.choice([1,-1])/r
    k1=kap(); k2=k1+R.choice([1,-1])*lu(R,1e-6,3)/r if R.random()<.7 else kap()*lu(R,.05,20)
    def leg(kind,u,k,o,L,start):
        "carrier passes V displaced by o along the left normal, direction u, curvature k; runs L from V along u (start) or arrives"
        n=(-u[1],u[0]); r=1/abs(k); g=1 if k>0 else -1; L=min(L,2.*r)
        if kind=='L':
            W=(V[0]+u[0]*L,V[1]+u[1]*L); return line(V,W) if start else line((V[0]-u[0]*L,V[1]-u[1]*L),V)
        F=(V[0]+n[0]*o,V[1]+n[1]*o)
        if kind=='A':
            c=(F[0]+g*r*n[0],F[1]+g*r*n[1]); sw=g*L/r; w=(V[0]-c[0],V[1]-c[1]); s=sw if start else -sw
            X=(c[0]+w[0]*math.cos(s)-w[1]*math.sin(s),c[1]+w[0]*math.sin(s)+w[1]*math.cos(s))
            rr=math.hypot(F[0]-c[0],F[1]-c[1]); return arc(V,X,c,rr,sw) if start else arc(X,V,c,rr,sw)
        # ellipse with bend k at parameter t: curvature pq/(p^2 s^2+q^2 c^2)^1.5
        t=R.uniform(-3,3); a=R.choice([1.,1.1,1.5,3.,.4]); m=(math.sin(t)**2+a*a*math.cos(t)**2)**1.5; p=a/(m*abs(k)); q=a*p
        # position and tangent in ellipse frame (ccw)
        tx,ty=-p*math.sin(t),q*math.cos(t); tl=math.hypot(tx,ty)
        d=u if g>0 else (-u[0],-u[1]) # ccw heading
        T=math.atan2(d[1],d[0])-math.atan2(ty,tx); x,y=p*math.cos(t),q*math.sin(t)
        c=(F[0]-(x*math.cos(T)-y*math.sin(T)),F[1]-(x*math.sin(T)+y*math.cos(T))); dt=L/tl
        fw=(g>0)==start  # the span runs ccw from V if g>0 and start
        return ell(c,p,q,T,t,t+dt,a=V) if fw else ell(c,p,q,T,t-dt,t,b=V)
    L1,L2=r*lu(R,.02,1.),r*lu(R,.02,1.)
    A=leg(kinds[0],u,k1,oh,L1,False); w=(back*math.cos(turn),math.sin(turn)); w=(w[0]*u[0]-w[1]*u[1],w[0]*u[1]+w[1]*u[0])
    if back<0: k2=-k2 if R.random()<.7 else k2
    B=leg(kinds[1],w,k2,ol,L2,True)
    # which stored end of each is V
    e=lambda s,want:'0' if (s[1],s[2])==V else '1'
    return A,B,e(A,0)+e(B,0),V,oh,ol,turn
if __name__=='__main__':
    seed,n,lane,eps=int(sys.argv[1]),int(sys.argv[2]),sys.argv[3],float(sys.argv[4]); which=sys.argv[5] if len(sys.argv)>5 else 'h2'
    R=random.Random(seed*1000+int(-math.log10(eps)*7)); cs=[]
    for i in range(n):
        kinds=R.choice('LAE')+R.choice('LAE')
        if kinds=='LL': kinds='LA'
        cs.append((kinds,)+corner(R,eps,kinds))
    o=ask([(eps,10.0,c[3],c[1],c[2]) for c in cs],which,lane)
    T=collections.Counter(); out=[]
    for c,z in zip(cs,o):
        k,A,B,sh,V,oh,ol,turn=c
        if z=='PANIC': T[k,'PANIC']+=1; out.append(('PANIC',c)); continue
        if not excused(z,sh): T[k,'refuse' if z[0]=='R' else 'run' if z[0]=='S' else 'named']+=1; continue
        T[k,'excused']+=1
        x=[y for y in seconds(A,B,(mpf(V[0]),mpf(V[1]))) if y[0]>10*eps]
        if x: T[k,'excused+far']+=1; out.append((k,eps,sh,A,B,oh,ol,turn,x))
    pickle.dump(out,open(f'{S}/g1.{which}.{seed}.{lane}.{eps}.p','wb'))
    ks=sorted({a for a,_ in T}); 
    for k in ks: print(k,{b:v for (a,b),v in sorted(T.items()) if a==k})
