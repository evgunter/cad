"boxes: a line or arc leg whose far end is known to a width w; the box excused, and what each member is. args seed n eps"
from g6 import *
R=random.Random(int(sys.argv[1])); n=int(sys.argv[2]); eps=float(sys.argv[3]); rows=[]
while len(rows)<n:
    k=R.choice(['L','A']); A,B,sh,V,oh,ol,turn=corner(R,eps,'A'+k)
    if sh!='10': continue
    w=lu(R,1e-5,1)*eps*R.choice([1,1,1000]); 
    if k=='L':
        m=[line((B[1],B[2]),(B[3]+R.uniform(-w,w),B[4]+R.uniform(-w,w))) for _ in '01']
    else:
        m=[tuple([B[0],B[1],B[2]]+[B[i]+R.uniform(-w,w) if i in(5,6,7) else B[i] for i in range(3,9)]) for _ in '01']
        # keep V within eps of each member's circle
        if any(abs(float(off(z,(mpf(V[0]),mpf(V[1])))))>.95*eps for z in m): continue
    rows.append((A,m,sh,V,w))
L=[f"{eps!r} 10.0 b plane {sh} {text(A)} {text(m[0])} {text(m[1])}" for A,m,sh,V,w in rows]
b=subprocess.run([f'{S}/tp-h2/release/reader-h2'],input='\n'.join(L),capture_output=True,text=True).stdout.split('\n')
T=collections.Counter(); ex=[]
for (A,m,sh,V,w),z in zip(rows,b):
    if z!='P|1|0': T['box '+z[:1]+('named' if z[0]=='P' else '')]+=1; continue
    T['box excused']+=1
    for B in m:
        x=[y for y in seconds(A,B,(mpf(V[0]),mpf(V[1]))) if y[0]>10*eps]
        if not x: continue
        g,e=gap(A,B); d,deep,far=x[-1]; X=[pt(B,t if B[0]=='L' else t+2*pi*mp.nint(((rng(B)[0]+rng(B)[1])/2-t)/(2*pi))) for t in roots(A,B)]; X=[p for p in X if abs(hypot(p[0]-V[0],p[1]-V[1])-d)<1e-3*d]
        r=max(s[7] for s in(A,B) if s[0]=='A'); rise=float(max(hypot(p[0]-e[0],p[1]-e[1]) for p in X)**2/2/r/eps)
        hu=(sum(s[7] for s in(A,B) if s[0]=='A')+float(hypot(*V)))*2.**-53
        c='round' if deep<=18*hu else 'touch' if g<=1.001*eps and rise<=1.001 else 'NEITHER'
        f=ask([(eps,10.,sh,A,B)],'h2')[0]; T['member',c,'f64 excused' if excused(f,sh) else 'f64 not']+=1
        if c=='NEITHER': ex.append((d/eps,deep/eps,float(g/eps),w/eps,excused(f,sh),A,m))
pickle.dump(ex,open(f'{S}/g8.{eps}.p','wb')); print(eps); [print('  ',k,v) for k,v in T.items()]
for e in sorted(ex,key=lambda e:-e[0])[:3]: print('  d/eps %.3g deep/eps %.3g extreme/eps %.3g width/eps %.3g'%e[:4],'f64 excuses it:',e[4],text(e[5]),'|',text(e[6][0]),'|',text(e[6][1]))
