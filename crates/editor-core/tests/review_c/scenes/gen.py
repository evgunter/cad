import random,sys
seed,n,mode=int(sys.argv[1]),int(sys.argv[2]),sys.argv[3]
r=random.Random(seed)
def f(x): return repr(round(x,6))
ELL=[((1,1,0),(1,1,1)),((2,1,0),(2,1,1)),((1,2,0),(1,2,1)),((0,0,1),(2,0,1)),((0,0,1),(0,2,1)),((0,0,0),(0,0,1)),((1,1,1),(1,2,1)),((1,1,1),(2,1,1))]
def e(a,b): return 'edge '+' '.join(f(v) for v in a+b)
def slab_edges(x,y,z):
    out=[]
    for a in x:
        for b in y: out.append(((a,b,z[0]),(a,b,z[1])))
    for a in x:
        for c in z: out.append(((a,y[0],c),(a,y[1],c)))
    for b in y:
        for c in z: out.append(((x[0],b,c),(x[1],b,c)))
    return out
for k in range(n):
    d=r.choice([.2,.3,.5])
    g=[1,1+d/2,1+d,1+d*1.5,1.9,2,2.3]
    zg=[-.3,0,d,.4,.6,1-d,1,1.3]
    m=r.choice(['wallx','wallx','both','top','top','tri','triwall','slope'])
    picks=[ELL[0]]
    if mode in('multi','own'):
        if r.random()<(.7 if mode=='multi' else .2): picks+=r.sample(ELL[1:],r.choice([1,1,2]))
    own=[]
    if m in('wallx','both'):
        x=(1,r.choice([1.05,1+d/2,1+d,1.9])); y=tuple(sorted(r.sample(g if m=='both' else g[1:],2)))
        if m=='both': y=(1,r.choice(g[1:]))
        z=tuple(sorted(r.sample(zg,2)))
        q=f"slab {f(x[0])} {f(x[1])} {f(y[0])} {f(y[1])} {f(z[0])} {f(z[1])}"; own=slab_edges(x,y,z)
    elif m=='top':
        gg=[.3,.5,1-d,1]+g[1:]
        x=tuple(sorted(r.sample(gg,2)));y=tuple(sorted(r.sample(gg,2)));z=(1,1.5)
        q=f"slab {f(x[0])} {f(x[1])} {f(y[0])} {f(y[1])} 1 1.5"; own=slab_edges(x,y,z)
    else:
        # a prism whose points are on a grid outside the L's inside corner
        while True:
            c=[1,1+d/4,1+d/2,1+d,1+1.5*d,1.95]
            p=[(r.choice(c),r.choice(c)) for _ in range(3)]
            if m=='triwall': p[0]=(1,p[0][1]);p[1]=(1,p[1][1])
            if m=='tri': p[0]=(1,p[0][1])
            if m=='slope': # an edge on the fill's own plane
                t=r.choice([0,.25,.5]);u=r.choice([.5,.75,1]); p[0]=(1+d*t,1+d*(1-t)); p[1]=(1+d*u,1+d*(1-u))
            a=(p[1][0]-p[0][0])*(p[2][1]-p[0][1])-(p[1][1]-p[0][1])*(p[2][0]-p[0][0])
            if abs(a)>1e-3: break
        if a<0: p.reverse()
        z=tuple(sorted(r.sample(zg,2)))
        q="prism 3 "+' '.join(f(v) for t in p for v in t)+f" {f(z[0])} {f(z[1])}"
        own=[((a,b,z[0]),(a,b,z[1])) for a,b in p]
    grp=[picks]
    if mode=='own' and own: picks+=r.sample(own,r.choice([1,1,2]))
    if mode=='seq':
        grp=[picks,r.sample(ELL[1:]+own,r.choice([1,1,2]))]
        if r.random()<.5: grp.reverse()
    ps=['ell',q]
    if r.random()<.3: ps.append('slab .4 .6 .4 .6 -.5 0')
    r.shuffle(ps)
    if mode=='own' : r.shuffle(picks)
    s=' // '.join(f"{f(d if i==0 or mode!='seq' else r.choice([d,d/2]))} "+' , '.join(e(*p) for p in gg) for i,gg in enumerate(grp))
    print(f"{mode}{seed}-{k}-{m} | {'ci' if k%8==0 else 'c'} | {' ; '.join(ps)} | {s}")
