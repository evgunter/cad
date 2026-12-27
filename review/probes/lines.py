import sys,random; sys.path.insert(0,'/tmp/claude-0/s/931986972901/scratchpad/n4')
from orc import *
from math import *
import glob,collections
binp=sys.argv[1]; eps=float(sys.argv[2]); mode=sys.argv[3]; N=int(sys.argv[4]); far=float(sys.argv[5]); seed=int(sys.argv[6]) if len(sys.argv)>6 else 0
random.seed(seed)
def unit(v):
    n=sqrt(sum(x*x for x in v)); return [x/n for x in v]
def rv(): return unit([random.gauss(0,1) for _ in range(3)])
def cross(a,b): return [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
rows=[];meta=[]
for i in range(N):
    size=10**random.uniform(-3,3) if eps<=1e-9 and mode!='LI' else 10**random.uniform(-2,1)
    ratio=random.choice([1.5,1/1.5,100,.01,10,.1,10**random.uniform(-2,2)])
    # ratio c/a ; greater is size or lesser
    a,c=(size,size*ratio)
    if max(a,c)>1000: a/=100;c/=100
    if min(a,c)<30*eps: continue
    o=[random.uniform(-far,far) for _ in range(3)]
    ax=rv(); u=unit(cross(ax,rv())); w=cross(ax,u)
    v=random.choice([0,pi/2,-pi/2,random.uniform(-1.57,1.57),pi/2-10**random.uniform(-6,-1),10**random.uniform(-6,-1)])
    ph=random.uniform(0,2*pi)
    rad=[cos(ph)*u[j]+sin(ph)*w[j] for j in range(3)]
    P=[a*cos(v)*rad[j]+c*sin(v)*ax[j] for j in range(3)]
    n=unit([cos(v)/a*rad[j]+sin(v)/c*ax[j] for j in range(3)])
    e=[cos(ph)*w[j]-sin(ph)*u[j] for j in range(3)]; nn=cross(n,e)
    th=random.choice([0,pi/2,random.uniform(0,pi),10**random.uniform(-6,-1)])
    d=unit([cos(th)*e[j]+sin(th)*nn[j] for j in range(3)])
    k=random.choice([-20,-15,-12,-11.5,-8,-5,-2,-1.2,-.9,-.5,0,.5,.9,1.2,2,5,8,11.5,12,15,20,random.uniform(-20,20)])
    off=k*eps
    if random.random()<.15: off=random.choice([-1,1])*min(a,c)*10**random.uniform(-6,0); off=max(off,-min(a,c))
    M=max(a,c); back=M*random.uniform(2.2,30 if mode=='L' else 3)
    q=[o[j]+P[j]+n[j]*off-d[j]*back for j in range(3)]
    span=(0.,back+M*random.uniform(2.2,5))
    rows.append(f"{mode} {fr([a,c]+o+ax+u+q+d+list(span))}"); meta.append((a,c,o,q,span,off/eps))
out=run(binp,'review_n4_probe::n4_io',rows,eps,f'line{mode}{eps}{seed}')
A=[m[0] for m in meta];C=[m[1] for m in meta]
F=[l.split() for l in out]
ax=[[float(x) for x in f[:3]] for f in F]; d=[[float(x) for x in f[3:6]] for f in F]
v,r1,r2,tv=lineread(A,C,[m[2] for m in meta],ax,[m[3] for m in meta],d)
tab=collections.Counter(); bad=[]
for i,f in enumerate(F):
    k=float(v[i])/eps; g=f[6]; 
    b=next((nme for lim,nme in [(-1e3,'<-1000'),(-20.5,'-1000..-20'),(-12,'-20..-12'),(-10,'-12..-10'),(-1,'-10..-1'),(0,'-1..0'),(1,'0..1'),(10,'1..10'),(12,'10..12'),(20.5,'12..20')] if k<lim),'>20')
    tab[(b,g)]+=1
    scale=(max(A[i],C[i])+max(map(abs,meta[i][2]))+max(map(abs,meta[i][3])))
    sl=1e-15*scale/eps*4
    why=None
    if g=='PANIC' : why='panic'
    elif g=='A' and k<1-sl-1e-6: why='missed'
    elif g=='T' and abs(k)>1+sl+1e-6: why='touch beyond eps'
    elif g=='I' and k>0: why='two for clear'
    elif g=='I':
        if len(f)!=13: why='count %d'%len(f)
        else:
            ts=[(float(f[8]),float(f[9])),(float(f[11]),float(f[12]))]
            e=max(max(t[0]-float(r),float(r)-t[1],0) for t,r in zip(ts,(r1[i],r2[i])))
            # off the surface rather than along
            if mode=='L':
                dd=d[i]; pts=[[meta[i][3][j]+dd[j]*t[0] for j in range(3)] for t in ts]
                q=np.array(pts,L)-np.array([meta[i][2]]*2,L); X=np.array([ax[i]]*2,L); H=(q*X).sum(1); rr=q-X*H[:,None]
                s=float(np.max(np.abs(sdist([A[i]]*2,[C[i]]*2,np.sqrt((rr*rr).sum(1)),H))))
                if s>4e-15*scale: why=f'root {s:.2e} off'
            elif e>1e-13*scale: why=f'root box misses by {e:.1e}'
    elif g=='R' and (abs(k)>12+sl or abs(k)<.95-sl): why='refused'
    if why: bad.append((why,k,meta[i][5],A[i],C[i],i,' '.join(f[6:])[:140]))
for k in sorted(tab,key=str): print(k,tab[k])
print(len(F),'bad',len(bad)); print(collections.Counter(b[0].split()[0] for b in bad))
for b in sorted(bad,key=lambda b:-abs(b[1]))[:12]: print(b)
