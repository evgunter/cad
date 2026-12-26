# folds: a leg from a joint V on a host back through the host's own point X, `back` away.
from geo import *
R=random.Random(int(sys.argv[1])); N=int(sys.argv[2]); offv=float(sys.argv[3])  # vertex off the carriers, in eps
cases=[];meta=[]
for i in range(N):
    eps=R.choice([1e-9,1e-6,1.37e-12]); far=R.choice([0,0,700.0]); O=(far+R.uniform(-1,1),far*.6+R.uniform(-1,1))
    r=lu(R,1e-2,10) if R.random()<.8 else lu(R,10,1000)
    th=R.uniform(-3,3); back=lu(R,20*eps,min(.05*r,.05)); s=-1
    V=(O[0]+r*math.cos(th),O[1]+r*math.sin(th)); X=(O[0]+r*math.cos(th-back/r),O[1]+r*math.sin(th-back/r))
    if offv:
        d=R.uniform(-offv,offv)*eps; V=(V[0]+d*math.cos(th),V[1]+d*math.sin(th))
    a0=(O[0]+r*math.cos(th-1),O[1]+r*math.sin(th-1))
    host=arc(a0,V,O,r,1.0)
    L=min(.3*r,.3) if R.random()<.7 else back*R.uniform(1.05,4)
    if R.random()<.5:
        d=(X[0]-V[0],X[1]-V[1]); n=math.hypot(*d); leg=line(V,(V[0]+d[0]/n*L,V[1]+d[1]/n*L)); kind='line'
    else:
        q=lu(R,max(1e-2,2*back),10) if R.random()<.6 else r*(1+R.choice([-1,1])*lu(R,1e-8,1e-1))
        if q<back: continue
        side=R.choice([1,1,-1]); c=circ3(V,X,q,side); sw=side*min(L/q,3.0)
        w=(V[0]-c[0],V[1]-c[1]); e=(c[0]+w[0]*math.cos(sw)-w[1]*math.sin(sw),c[1]+w[0]*math.sin(sw)+w[1]*math.cos(sw))
        leg=arc(V,e,c,q,sw); kind='arc'
    a,b,sh=(host,leg,'10') if R.random()<.5 else (leg,host,'01')
    cases.append((eps,10.0,sh,a,b)); meta.append((kind,V,host,leg,r))

W=sys.argv[4] if len(sys.argv)>4 else 'fi'
for lane in W:
    out=ask(cases,lane=lane); T=collections.Counter(); sec=[];own=[]
    for c,m,o in zip(cases,meta,out):
        eps=c[0]; V=m[1]; allx=crossings(m[2],m[3]); d=lambda x:hypot(x[0]-V[0],x[1]-V[1])
        near=min([d(x) for x in allx],default=None); j=judge(m[2],m[3],V)
        second=[x for x in j if x[0]>10*eps and x[0]!=near]; mine=[x for x in j if x[0]>10*eps and x[0]==near]
        ex=excused(o,c[2]); how='excused' if ex else {'R':'refuse','S':'run','P':'named'}.get(o[0],o[:20])
        T['second' if second else 'own off V' if mine else 'none',how]+=1
        if ex and second: sec.append((float(min(second[0][1],second[0][2])/eps),float(second[0][0]/eps),float(min(second[0][1],second[0][2])/m[4]),c,m[0]))
        if ex and mine: own.append((float(mine[0][0]/mp.sqrt(2*m[4]*eps)),float(mine[0][0]/eps),float(mine[0][1]/eps),float(mine[0][2]/eps),c,m[0]))
    print(lane,dict(T)); sec.sort(key=lambda x:-x[0]); own.sort(key=lambda x:-x[0])
    for x in sec[:2]: print('  SECOND depth/ε %.3g at %.3g ε, depth/r %.2g eps %g %s'%(x[0],x[1],x[2],x[3][0],x[4]))
    print('  max depth/r of a second excused',max([x[2] for x in sec],default=0))
    for x in own[:2]: print('  OWN dist/sqrt(2rε) %.3g, %.3g ε, depth before %.3g after %.3g'%x[:4],x[5],x[4][0],x[4][2],text(x[4][3]),text(x[4][4]))
    if len(sys.argv)>5:
        with open(sys.argv[5],'w') as f:
            for c,m,o in zip(cases,meta,out):
                near=[d for d in judge(m[2],m[3],m[1]) if d[0]>10*c[0]]
                a,b=(c[3],c[4]) if c[2]=='10' else (c[4],c[3])
                f.write(f"{c[0]!r} {text(a)} {text(b)}\n")
        with open(sys.argv[5]+'.how','w') as f:
            for c,m,o in zip(cases,meta,out):
                j=[x for x in judge(m[2],m[3],m[1]) if x[0]>10*c[0]]
                f.write(f"{'cross' if j else 'none'} {'excused' if excused(o,c[2]) else {'R':'refuse','S':'run','P':'named'}.get(o[0])} {float(max([x[0] for x in j],default=0)/c[0]):.3g}\n")
