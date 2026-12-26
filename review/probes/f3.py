# an ellipse host at the joint V, the leg (ellipse, circle or line) through V and through the host's point X `back` away
from geo import *
R=random.Random(int(sys.argv[1])); N=int(sys.argv[2]); offv=float(sys.argv[3])
def through(V,X,p,q,tilt,r):
    "ellipse of axes p,q,tilt through V and X"
    d=(mpf(X[0])-mpf(V[0]),mpf(X[1])-mpf(V[1])); u,v=d[0]*cos(tilt)+d[1]*sin(tilt),d[1]*cos(tilt)-d[0]*sin(tilt)
    m=atan2(-u/p,v/q)+(pi if r else 0); s=hypot(*d)/2/hypot(p*sin(m),q*cos(m))
    if r: s=-s
    if abs(s)>=.9: return None
    h=mp.asin(s); t=m-h; x,y=p*cos(t),q*sin(t)
    return (float(mpf(V[0])-(x*cos(tilt)-y*sin(tilt))),float(mpf(V[1])-(x*sin(tilt)+y*cos(tilt)))),float(t),float(2*h)
cases=[];meta=[]
while len(cases)<N:
    eps=R.choice([1e-9,1e-6,1.37e-12]); f=R.choice([0,0,700.]); O=(f+R.uniform(-1,1),.6*f+R.uniform(-1,1))
    P=lu(R,.1,10); Q=P*lu(R,1e-2,1); T=R.uniform(0,3)
    th=R.choice([0,math.pi/2,R.uniform(-3,3)])+R.choice([0,lu(R,1e-6,1e-1)]); 
    H=('E',0,0,0,0,O[0],O[1],P,Q,T,0,1)
    V=pt(H,th); sp=math.hypot(P*math.sin(th),Q*math.cos(th)); back=lu(R,20*eps,.03*min(sp,Q*Q/P if R.random()<.5 else Q))
    X=pt(H,th-back/sp); 
    n=(math.cos(th)*Q,math.sin(th)*P); k=math.hypot(*n); w=R.uniform(-offv,offv)*eps
    n=(n[0]*math.cos(T)-n[1]*math.sin(T),n[0]*math.sin(T)+n[1]*math.cos(T))
    V=(float(V[0]+n[0]/k*w),float(V[1]+n[1]/k*w)); X=tuple(float(x) for x in X)
    host=ell(O,P,Q,T,th-.5,th,b=V)
    kind=R.choice(['line','small','like','ell','circle'])
    if kind=='line':
        d=(X[0]-V[0],X[1]-V[1]); z=math.hypot(*d); L=R.choice([.2*P,back*R.uniform(1.05,4)]); leg=line(V,(V[0]+d[0]/z*L,V[1]+d[1]/z*L))
    else:
        if kind=='small': g=lu(R,back,.1); p,q,t=g,g*R.uniform(.5,2),R.uniform(0,3)
        elif kind=='like': p,q,t=P*(1+R.choice([-1,1])*lu(R,1e-9,1e-1)),Q*(1+R.choice([-1,1])*lu(R,1e-9,1e-1)),T
        elif kind=='circle': p=q=lu(R,max(back,.01),10); t=0
        else: p,q,t=lu(R,.03,3),lu(R,.03,3),R.uniform(0,3)
        z=through(V,X,p,q,t,R.random()<.5)
        if not z: continue
        c,t0,dt=z; L=R.choice([.5*math.copysign(1,dt),dt*R.uniform(1.05,4)])
        if abs(L)<abs(dt) : L=1.2*dt
        if abs(L)>6: continue
        if kind=='circle':
            w=(V[0]-c[0],V[1]-c[1]); e=(c[0]+w[0]*math.cos(L)-w[1]*math.sin(L),c[1]+w[0]*math.sin(L)+w[1]*math.cos(L)); leg=arc(V,e,c,p,L)
        elif L>0: leg=ell(c,p,q,t,t0,t0+L,a=V)
        else: leg=ell(c,p,q,t,t0+L,t0,b=V)
    e='1' if leg[0]=='E' and leg[3:5]==V else '0'
    a,b,sh=(host,leg,'1'+e) if R.random()<.5 else (leg,host,e+'1')
    cases.append((eps,10.0,sh,a,b)); meta.append((kind,V,X,host,leg,P))
def cross(a,b,V,X):
    "signed heights of the leg off the host, sampled log-fine about V and to its end; sign changes past 10 eps"
    (b0,b1)=rng(b); tv=par(b,V); end=b1 if abs(tv-b0)<abs(tv-b1) else b0; out=[]; last=None; deep=0
    dx=abs(par(b,X)-tv); hs=[]
    W=abs(end-tv); fr=sorted({mpf(10)**(mpf(k)/6) for k in range(-54,1)}|{dx/W*mpf(m)/8 for m in range(1,24)})
    for f in fr:
        if f>1: continue
        p=pt(b,tv+(end-tv)*f); s=par(a,p)
        if not rng(a)[0]<=s<=rng(a)[1]: continue
        hs.append((f,off(a,p),hypot(p[0]-V[0],p[1]-V[1])))
    for (f,h,d),(g,k,e) in zip(hs,hs[1:]):
        deep=max(deep,abs(h))
        if h*k<0: out.append((float(e),float(deep),float(max(abs(z[1]) for z in hs if z[0]>f))))
    return out
for lane in sys.argv[4]:
    out=ask(cases,lane=lane); T=collections.Counter(); bad=[]
    for c,m,o in zip(cases,meta,out):
        ex=excused(o,c[2]); how='excused' if ex else {'R':'refuse','S':'run','P':'named'}.get(o[0],o[:20])
        j=[x for x in cross(m[3],m[4],m[1],m[2]) if x[0]>10*c[0] and x[1]>3e-15*(1+abs(m[1][0]))] if ex or how=='named' else [None]
        T[m[0],'-' if how in('refuse','run') else 'cross' if j else 'none',how]+=1
        if ex and j: x=j[-1]; bad.append((min(x[1],x[2])/c[0],x[0]/c[0],m[0],c,x))
    print(lane,dict(T)); bad.sort(key=lambda b:-b[0])
    for b in bad[:3]: print('  lens %.3gε at %.3gε = %.3g m'%(b[0],b[1],b[1]*b[3][0]),b[2],b[3][0],b[3][2],text(b[3][3]),text(b[3][4]))
