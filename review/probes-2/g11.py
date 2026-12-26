"two ellipses (or ellipse, circle) that pass each other within the zero, no shared end, both orders, against exact roots"
from g1 import *
R=random.Random(int(sys.argv[1])); n=int(sys.argv[2]); T=collections.Counter(); cs=[]; ex={}
def at(V,u,k,a,t,L):
    m=(math.sin(t)**2+a*a*math.cos(t)**2)**1.5; p=a/(m*k); q=a*p; tx,ty=-p*math.sin(t),q*math.cos(t); tl=math.hypot(tx,ty)
    T_=math.atan2(u[1],u[0])-math.atan2(ty,tx); x,y=p*math.cos(t),q*math.sin(t)
    c=(V[0]-(x*math.cos(T_)-y*math.sin(T_)),V[1]-(x*math.sin(T_)+y*math.cos(T_))); return ell(c,p,q,T_,t-L/tl,t+L/tl)
while len(cs)<n:
    eps=R.choice([1e-6,1e-9]); k1=1/lu(R,.05,5); k2=k1*(1-lu(R,.02,.95)); d=lu(R,.02,.9)*eps; h=R.uniform(0,6); u=(math.cos(h),math.sin(h)); nn=(-u[1],u[0]); V=(R.uniform(-1,1),R.uniform(-1,1))
    W=(V[0]-nn[0]*d,V[1]-nn[1]*d); r=k2*d/(k1-k2)/eps
    a1,a2=R.choice([1.,1.2,2,.5]),R.choice([1.2,2,.5]); L=.2/k1
    A=at(W,u,k1,a1,R.uniform(-3,3),L); B=at(V,u,k2,a2,R.uniform(-3,3),L)
    X=[pt(B,t) for t in roots(A,B)]; X=[x for x in X if float(hypot(x[0]-V[0],x[1]-V[1]))<.15/k1]
    if len(X)!=2: T['oracle other']+=1; continue
    cs.append((eps,A,B,X,V,u,r,d/eps))
for lane in 'fi':
    o=ask([(c[0],10.,'',c[1],c[2]) for c in cs],'h2',lane); w=ask([(c[0],10.,'',c[2],c[1]) for c in cs],'h2',lane)
    def say(z,c):
        s=z.split('|')
        if s[0]=='R' and 'Stretch' not in s[1]: return 'R'
        ps=[p for f in (s[1:] if s[0]!='R' else s[2:]) for p in f.split(';') if p]; ps=[tuple(map(float,p.split('@')[-1].split(',')[:2])) for p in ps]
        if len(ps)==1:
            q=ps[0]; x=max(float(hypot(x[0]-V[0],x[1]-V[1])) for x in c[3]) if (V:=c[4]) else 0
            return 'touch' if math.hypot(q[0]-V[0],q[1]-V[1])<.3*x else 'one, off'
        if len(ps)==2:
            e=max(min(float(hypot(x[0]-p[0],x[1]-p[1])) for p in ps) for x in c[3])/float(hypot(c[3][0][0]-c[3][1][0],c[3][0][1]-c[3][1][1]))
            return 'two' if e<.1 else 'two, off %.1f'%e
        return s[0]+str(len(ps))
    for c,a,b in zip(cs,o,w):
        cl='rise<.9' if c[6]<.9 else 'rise>1.1' if c[6]>1.1 else 'edge'; k=(lane,cl,say(a,c),say(b,c)); T[k]+=1; ex.setdefault(k,(c[0],text(c[1]),text(c[2]),c[6],c[7],a[:260],b[:260]))
for k,v in sorted(T.items(),key=str): print(v,k)
for k,e in ex.items():
    if k[2]!=k[3] or 'off' in k[2] or (k[1]=='rise<.9' and k[2]=='two') or (k[1]=='rise>1.1' and k[2]=='touch'): print(k,e)
