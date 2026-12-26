# sound joints: corners, smooth joints, cusps that part; and far ends. exact vertices
from geo import *
R=random.Random(int(sys.argv[1])); N=int(sys.argv[2]); cases=[];meta=[]
for i in range(N):
    eps=R.choice([1e-9,1e-6,1.37e-12]); f=R.choice([0,0,700.]); V=(f+R.uniform(-1,1),.6*f+R.uniform(-1,1)); h=R.uniform(0,6)
    def leg(h,k,L):
        if k==0: return line(V,(V[0]+L*math.cos(h),V[1]+L*math.sin(h)))
        r=1/abs(k); g=1 if k>0 else -1; c=(V[0]-g*r*math.sin(h),V[1]+g*r*math.cos(h)); w=(V[0]-c[0],V[1]-c[1]); s=g*min(L/r,3)
        return arc(V,(c[0]+w[0]*math.cos(s)-w[1]*math.sin(s),c[1]+w[0]*math.sin(s)+w[1]*math.cos(s)),c,r,s)
    def rev(s):
        if s[0]=='L': return ('L',s[3],s[4],s[1],s[2])
        return ('A',s[3],s[4],s[1],s[2],s[5],s[6],s[7],-s[8])
    curv=lambda:R.choice([0,1,-1])*lu(R,.05,50)
    kind=R.choice(['corner','smooth','cusp','fold','short'])
    k1=curv(); L=lu(R,1e-3,1)
    if kind=='corner': k2=curv(); t=R.choice([1,-1])*lu(R,1e-2,3.1)
    elif kind=='smooth': k2=R.choice([curv(),k1,-k1]); t=math.pi
    elif kind=='cusp': k2=R.choice([curv(),-k1,k1*(1+R.choice([1,-1])*lu(R,1e-6,.5))]); t=0.
    else: k2=R.choice([k1,k1]); t=R.choice([0,R.choice([1,-1])*lu(R,1e-3,.5)*eps/L])
    L2=lu(R,.05,1) if kind!='short' else lu(R,.05,500)*eps
    if kind in('fold','short'): L2=min(L2,L) if kind=='short' else L*R.uniform(.2,1)
    a=rev(leg(h,k1,max(L,L2) if kind=='short' else L)); b=leg(h+t,k2,L2)
    if kind=='short' and R.random()<.5: a,b=rev(b),rev(a)
    sh='10'
    cases.append((eps,10.0,sh,a,b)); meta.append((kind,V))
for lane in 'fi':
    out=ask(cases,lane=lane); T=collections.Counter(); ex={}
    for c,m,o in zip(cases,meta,out):
        how='excused' if excused(o,c[2]) else {'R':'refuse','S':'run','P':'named'}.get(o[0],o[:20]); a,b=c[3],c[4]; V=(mpf(m[1][0]),mpf(m[1][1])); e=c[0]; note=''
        if m[0] in('corner','smooth','cusp'):
            if how!='excused':
                j=[x for x in judge(a,b,V) if x[0]>10*e]; far=[off(a,(mpf(b[3]),mpf(b[4])))/e,off(b,(mpf(a[1]),mpf(a[2])))/e]
                note=' (crosses)' if j else ' (an end near)' if min(map(abs,far))<11 else ' SOUND'
        else:
            s=min(rng(a)[1]*(1 if a[0]=='L' else a[7]),rng(b)[1]*(1 if b[0]=='L' else b[7]))/e; note=' short<1ε' if s<1 else ' 1..10ε' if s<10 else ' 10..20ε' if s<20 else ''
        k=(m[0]+note,how); T[k]+=1; ex.setdefault(k,(c,o))
    print(lane); [print('  ',k,v) for k,v in sorted(T.items())]
    for k,(c,o) in ex.items():
        if 'SOUND' in k[0] or (k[0] in('fold','short') and k[1]=='excused'): print('  ',k,c[0],text(c[3]),text(c[4]),o[:300])
