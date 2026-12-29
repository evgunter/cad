from meet2 import *
random.seed(int(sys.argv[1])); N=int(sys.argv[2])
bad=ref_only=acc=0; w=[0.0]*3; order=mirror=nudge=0; wc=(0,)
lost={}
for _ in range(N):
    o=(random.uniform(.5,3),random.uniform(-1,1)); small=random.random()<.3
    h=random.uniform(0,6.283); t=random.uniform(.02,3.12) if not small else random.choice([1,-1])*10**random.uniform(-6,-1.5)+random.choice([0,math.pi])
    p=[];opp=[]
    for f in (h,h+t):
        n=(math.cos(f),math.sin(f)); kd=random.choice('LCc')
        if kd=='L': d=random.choice([1,-1])*10**random.uniform(-3,.3); p.append(['L',n,n[0]*o[0]+n[1]*o[1]]); opp.append(d)
        else:
            r=10**random.uniform(-4,3) if random.random()<.3 else 10**random.uniform(-1.5,1); s=1 if kd=='C' else -1
            c=(o[0]-s*n[0]*r,o[1]-s*n[1]*r); d=r*random.choice([1,-1])*10**random.uniform(-3,0) if random.random()<.7 else r*random.uniform(-.999,2); p.append(['C',c,r]); opp.append(d)
    m=random.random()
    if m<.25: opp[1]=opp[0]
    elif m<.5: opp[1]=-opp[0]
    elif m<.6: opp[random.randrange(2)]=0.0
    q=[]
    for c,d in zip(p,opp): q.append((c[0],c[1],c[2]+d))
    if any(c[0]=='C' and c[2]<=1e-5 for c in q): continue
    if q[0][0]==q[1][0]=='L' and small and abs(t)<1e-5: continue
    x=refc(q,o); at,cl,car,e=meet2(q,o)
    # lemma: crossing half way too, in the old sense, whatever the two moves
    if x is None:
        if cl>1e-6: bad+=1; print("ACCEPTS",q,o,cl)
        continue
    if at is None:
        # true sine at x
        ref_only+=1; r=[1.0 if c[0]=='L' else c[2] for c in q]
        nr=lambda c:c[1] if c[0]=='L' else ((float(x[0])-c[1][0])/c[2],(float(x[1])-c[1][1])/c[2])
        a,b=nr(q[0]),nr(q[1]); s=abs(a[0]*b[1]-a[1]*b[0]); lost['sine>1e-6' if s>1e-6 else 'flat']=lost.get('sine>1e-6' if s>1e-6 else 'flat',0)+1
        if s>1e-6: print("REFUSES",q,o,s)
        continue
    mid=[(c[0],c[1],c[2]+d/2) for c,d in zip(p,opp)]
    if refc(p,o) is not None and refc(mid,o) is None: bad+=1; print("LEMMA FAILS",p,opp)
    size=max([1.0,abs(float(x[0])),abs(float(x[1]))]+[abs(c[2]) for c in q]+[abs(z) for c in q if c[0]=='C' for z in c[1]])
    er=math.hypot(float(D(at[0])-x[0]),float(D(at[1])-x[1])); f=er*min(1,cl)/size
    if f>w[0]: w[0]=f; wc=(f,er,cl,q,o)
    if meet2(q[::-1],o)[0]!=at: order+=1
    mi=[(c[0],(c[1][0],-c[1][1]),c[2]) for c in q]; k=meet2(mi,(o[0],-o[1]))[0]
    if k is None or (k[0],-k[1])!=at: mirror+=1
    if meet2(q,(math.nextafter(o[0],9),math.nextafter(o[1],-9)))[0]!=at: nudge+=1
    acc+=1
print("answered",acc,"true crossings refused",lost,"bad",bad,"| bits differ: naming",order,"mirror",mirror,"old corner a rounding away",nudge)
print("worst error x sine / size",wc)
