"two-leg loops, both vertices shared, in every pair; ends up to .95 eps off. args seed n lane eps"
from g1 import *
def through(V,X,p,q,tilt,r):
    d=(mpf(X[0])-mpf(V[0]),mpf(X[1])-mpf(V[1])); u,v=d[0]*cos(tilt)+d[1]*sin(tilt),d[1]*cos(tilt)-d[0]*sin(tilt)
    m=atan2(-u/p,v/q)+(pi if r else 0); s=hypot(*d)/2/hypot(p*sin(m),q*cos(m))
    if r: s=-s
    if abs(s)>=.95: return None
    h=mp.asin(s); t=m-h; x,y=p*cos(t),q*sin(t)
    return (float(mpf(V[0])-(x*cos(tilt)-y*sin(tilt))),float(mpf(V[1])-(x*sin(tilt)+y*cos(tilt)))),float(t),float(2*h)
def mk(R,k,V,X,eps,exact,r):
    j=lambda P:P if exact else (P[0]+R.uniform(-.6,.6)*eps,P[1]+R.uniform(-.6,.6)*eps)
    if k=='L': return line(V,X),'01'
    v,x=j(V),j(X); D=math.hypot(X[0]-V[0],X[1]-V[1])
    if k=='A':
        side=R.choice([1,-1]); r=max(r,.55*D); c=circ3(v,x,r,side); sw=side*2*math.asin(min(1,D/2/r)); return arc(V,X,c,r,sw),'01'
    a=R.choice([1.,1.05,1.5,3.]); z=through(v,x,r,r*a,R.uniform(0,3),R.random()<.5)
    if not z: return None
    c,t0,dt=z
    return (lambda p,q,t:(ell(c,p,q,t,t0,t0+dt,a=V,b=X),'01') if dt>0 else (ell(c,p,q,t,t0+dt,t0,a=X,b=V),'10'))
seed,n,lane,eps=int(sys.argv[1]),int(sys.argv[2]),sys.argv[3],float(sys.argv[4]); R=random.Random(seed); cs=[]
def ellv(V,X,eps,exact,r):
    j=lambda P:P if exact else (P[0]+R.uniform(-.6,.6)*eps,P[1]+R.uniform(-.6,.6)*eps)
    p,q,t=r,r*R.choice([1.,1.05,1.5,3.]),R.uniform(0,3); z=through(j(V),j(X),p,q,t,R.random()<.5)
    if not z: return None
    c,t0,dt=z; return (ell(c,p,q,t,t0,t0+dt,a=V,b=X),'01') if dt>0 else (ell(c,p,q,t,t0+dt,t0,a=X,b=V),'10')
while len(cs)<n:
    kinds=R.choice('LAE')+R.choice('AE'); D=lu(R,1e-4,1); h=R.uniform(0,6); f=R.choice([0,1.]); V=(f*R.uniform(-1,1),f*R.uniform(-1,1)); X=(V[0]+D*math.cos(h),V[1]+D*math.sin(h)); ex=R.random()<.3
    r=lu(R,D,3e3*D) if R.random()<.5 else D*D/eps*lu(R,.01,3); r=min(max(r,D),1e4); r2=r*(1+R.choice([1,-1])*lu(R,1e-8,.6)) if R.random()<.6 else lu(R,D,1e2*D)
    s=[ellv(V,X,eps,ex,x) if k=='E' else mk(R,k,V,X,eps,ex,x) for k,x in zip(kinds,(r,r2))]
    if None in s: continue
    (A,sa),(B,sb)=s; cs.append((kinds,A,B,f'{sa[0]}{sb[0]},{sa[1]}{sb[1]}',V,X))
o=ask([(eps,10.0,c[3],c[1],c[2]) for c in cs],'h2',lane); T=collections.Counter(); bad=[]
for (k,A,B,sh,V,X),z in zip(cs,o):
    if z=='PANIC': T[k,'PANIC']+=1; print(k,sh,text(A),text(B)); continue
    if not excused(z,sh): T[k,z[0]]+=1; continue
    T[k,'excused']+=1; tv=par(B,(mpf(V[0]),mpf(V[1]))); b0,b1=rng(B)
    w=max(abs(off(A,pt(B,b0+(b1-b0)*mpf(i)/64))) for i in range(65))
    if w<eps: T[k,'excused, no width']+=1; bad.append((float(w/eps),'width',eps,sh,A,B))
    x=[y for y in seconds(A,B,(mpf(V[0]),mpf(V[1]))) if y[0]>10*eps]
    for t in roots(A,B):
        if B[0]!='L': t+=2*pi*mp.nint(((b0+b1)/2-t)/(2*pi))
        if b0<=t<=b1:
            p=pt(B,t); s=par(A,p); dd=min(hypot(p[0]-V[0],p[1]-V[1]),hypot(p[0]-X[0],p[1]-X[1]))
            if rng(A)[0]<=s<=rng(A)[1] and dd>10*eps: T[k,'excused, crosses']+=1; bad.append((float(dd),'cross',float(w/eps),float(dd/eps),eps,sh,A,B)); break
for k in sorted({a for a,_ in T}): print(lane,eps,k,{b:v for (a,b),v in sorted(T.items()) if a==k})
for b in sorted([b for b in bad if b[1]=='cross'],key=lambda b:-b[0])[:3]: print(b[:5],b[5],text(b[6]),'|',text(b[7]))
for b in [b for b in bad if b[1]=='width'][:2]: print(b[:4],text(b[4]),'|',text(b[5]))
