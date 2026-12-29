"""zn_mc.py <dir> <build> <set>...: volumes against a count of points read off the scene; ties whose vertices stand at one place"""
import sys,glob,re,collections,numpy as np
N=1_000_000; rng=np.random.default_rng(3)
def poly(px,py,pts):
    q=[]
    for i,(x,y,b) in enumerate(pts):
        X,Y,_=pts[(i+1)%len(pts)]; q.append((x,y))
        if b:
            a=4*np.arctan(b); c=complex(X-x,Y-y); p0=complex(x,y); ctr=p0+c/2+1j*c/2*(1/np.tan(a/2))
            for t in np.linspace(0,1,721)[1:-1]: z=ctr+(p0-ctr)*np.exp(1j*a*t); q.append((z.real,z.imag))
    s=np.zeros(len(px),bool)
    for (x1,y1),(x2,y2) in zip(q,q[1:]+q[:1]):
        if y1==y2: continue
        s^=((y1>py)!=(y2>py))&(px<(x2-x1)*(py-y1)/(y2-y1)+x1)
    return s
def make(w,P):
    v=lambda a,b:np.array(list(map(float,w[a:b]))); o,x,y=v(2,5),v(5,8),v(8,11); z=np.cross(x,y); d=P-o; a,b,c=d@x,d@y,d@z
    if w[0]=='rod': return (a*a+b*b<float(w[11])**2)&(c>0)&(c<float(w[12]))
    if w[0]=='torus': return (np.hypot(a,c)-float(w[11]))**2+b*b<float(w[12])**2
    k=12 if w[0]=='ext' else 11; pts=[tuple(map(float,p.split(','))) for p in w[k:]]
    if w[0]=='ext': return poly(a,b,pts)&(c>0)&(c<float(w[11]))
    return poly(np.hypot(a,c),b,pts)
d,b=sys.argv[1:3]
for s in sys.argv[3:]:
    vol={}; ties=collections.Counter()
    for f in glob.glob(f'{d}/o-{b}-{s}-?.txt'):
        for l in open(f):
            q=l.rstrip('\n').split('\t')
            if q[0]=='B': vol[q[1],q[2]]=float(re.search(r'vol=(\S+)',q[3])[1]); ties['geo '+q[3][-5:]]+=1
            if q[0]=='N':
                at=q[5].split('|')
                if q[3]=='tied' and at[0][0]=='V':
                    ties['tied vertices']+=1
                    if len(set(at))<len(at): ties['TIED AT ONE PLACE']+=1; print('ONE PLACE',q[1:3],at,q[4][:160])
                if q[3]=='tied' and at[0][0]!='V' and len(set(at))<len(at): ties['tied '+at[0][0]+' with same corners']+=1
    P=rng.uniform(-3.2,3.2,(N,3)); cell=6.4**3/N; n=bad=0; S={}; name=None
    for l in list(open(f'{d}/{s}.txt')):
        w=l.split()
        if w[0]=='scene': name=w[1]; S={}; go=any(k[0]==name for k in vol); continue
        if not go: continue
        if w[0]=='I': r=np.logical_and.reduce([S[m] for m in w[2:]])
        elif w[0]=='U': r=np.logical_or.reduce([S[m] for m in w[2:]])
        elif w[0]=='S': r=S[w[2]]&~np.logical_or.reduce([S[m] for m in w[3:]])
        else: r=make(w,P)
        S[w[1]]=r
        if (name,w[1]) in vol:
            m=r.sum(); v=m*cell; sg=cell*max(3,m*(1-m/N))**.5; n+=1
            if not abs(v-vol[name,w[1]])<5*sg: bad+=1; print('MC',name,w[1],vol[name,w[1]],'points',round(v,4),'sigma',round(sg,4))
    print(s,'held to points',n,'off',bad,dict(ties))
