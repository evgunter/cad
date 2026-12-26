# base against head over drawn pairs: plane and space, f64 and Interval
from geo import *
R=random.Random(int(sys.argv[1])); N=int(sys.argv[2])
def shape(P,eps,h):
    k=R.choice('LAE'); L=lu(R,1e-3,3)
    if k=='L':
        x=R.choice([0,0,R.uniform(-1,1)*L,R.uniform(-1,1)*eps*20]); a=(P[0]-x*math.cos(h),P[1]-x*math.sin(h)); return line(a,(a[0]+L*math.cos(h),a[1]+L*math.sin(h)))
    if k=='A':
        r=lu(R,.01,10); g=R.choice([1,-1]); c=(P[0]-g*r*math.sin(h),P[1]+g*r*math.cos(h)); t=math.atan2(P[1]-c[1],P[0]-c[0])-R.choice([0,0,R.uniform(0,3)]); w=g*min(L/r,6.2)
        f=lambda t:(c[0]+r*math.cos(t),c[1]+r*math.sin(t)); return arc(f(t),f(t+w),c,r,w)
    p=lu(R,.05,5);q=p*lu(R,.05,1); T=R.uniform(0,3); s=h-T; t=math.atan2(-math.cos(s)*q/p*p/q*(1), math.sin(s)*1.0)
    # tangent (-p sin t, q cos t) along s
    t=math.atan2(-math.cos(s)/p,math.sin(s)/q); u,v=p*math.cos(t),q*math.sin(t)
    c=(P[0]-u*math.cos(T)+v*math.sin(T),P[1]-u*math.sin(T)-v*math.cos(T)); t0=t-R.choice([0,0,R.uniform(0,2)]); w=min(L/p,3)
    return ell(c,p,q,T,t0,t0+w)
cases=[]
for i in range(N):
    eps=R.choice([1e-9,1e-6,1.37e-12]); f=R.choice([0,0,700.]); P=(f+R.uniform(-1,1),.6*f+R.uniform(-1,1)); h=R.uniform(0,6)
    d=R.choice([0,0,lu(R,1e-13,1e-7),R.choice([1,-1])*lu(R,.05,30)*eps]); a=shape(P,eps,h)
    b=shape((P[0]-d*math.sin(h),P[1]+d*math.cos(h)),eps,h+R.choice([0,0,math.pi,R.uniform(0,6),lu(R,1e-9,1e-1),math.pi+lu(R,1e-9,1e-1)]))
    cases.append((eps,10.0,'',a,b))
for mode in sys.argv[3:]:
    for lane in 'fi':
        n,o=[ask(cases,w,lane,mode) for w in('head','base')]; T=collections.Counter(); ex={}
        for c,x,y in zip(cases,n,o):
            X,Y=x.split('|'),y.split('|')
            k='same' if X[:2]==Y[:2] else f'{Y[0]+(" "+Y[1] if Y[0]=="R" else str(Y[1].count(";")+1))}->{X[0]+(" "+X[1] if X[0]=="R" else str(X[1].count(";")+1))} joined={"y" if X[0]!="R" and X[2] else "n"}'
            T[k+(' joined' if k=='same' and X[0]!='R' and X[2] else '')]+=1; ex.setdefault(k,(c,x,y))
        print(mode,lane,T.most_common(12))
        if mode=='space' or lane=='f':
            for k,(c,x,y) in ex.items():
                if k!='same' and mode=='space': print('   ',k,c[0],text(c[3]),text(c[4]),'\n      head',x,'\n      base',y)
