import sys,random; sys.path.insert(0,'/tmp/claude-0/s/931986972901/scratchpad/n4')
from orc import *
from math import *
import collections
binp=sys.argv[1]; eps=float(sys.argv[2]); N=int(sys.argv[3]); far=float(sys.argv[4]); seed=int(sys.argv[5]); random.seed(seed)
def unit(v):
    n=sqrt(sum(x*x for x in v)); return [x/n for x in v]
def rv(): return unit([random.gauss(0,1) for _ in range(3)])
def cross(a,b): return [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
rows=[];meta=[]
for i in range(N):
    ratio=random.choice([1.5,1/1.5,100,.01,10,.1]); a,c=1.,ratio
    if random.random()<.3: a,c=1/ratio,1.
    o=[random.uniform(-far,far) for _ in range(3)]; ax=rv(); u=unit(cross(ax,rv())); w=cross(ax,u)
    v=random.choice([0,pi/2,random.uniform(-1.57,1.57),pi/2-10**random.uniform(-6,-1)]); ph=random.uniform(0,6.28)
    rad=[cos(ph)*u[j]+sin(ph)*w[j] for j in range(3)]
    P=[a*cos(v)*rad[j]+c*sin(v)*ax[j] for j in range(3)]; n=unit([cos(v)/a*rad[j]+sin(v)/c*ax[j] for j in range(3)])
    e=[cos(ph)*w[j]-sin(ph)*u[j] for j in range(3)]; nn=cross(n,e); th=random.uniform(0,pi)
    d=unit([cos(th)*e[j]+sin(th)*nn[j] for j in range(3)])
    off=random.choice([-1,1])*min(a,c)*10**random.uniform(-9,0) if random.random()<.6 else random.uniform(-1500,1500)*eps
    off=max(off,-min(a,c)); M=max(a,c); back=M*random.uniform(1.1,5)
    q=[o[j]+P[j]+n[j]*off-d[j]*back for j in range(3)]
    rows.append(f"Q {fr([a,c]+o+ax+u+q+d+[0.,1.])}"); meta.append((a,c,o,q))
out=run(binp,'review_n4_probe::n4_io',rows,eps,f'q{eps}{seed}'); F=[l.split(' ; ') for l in out]
H=[f[0].split() for f in F]
ax=[[float(x) for x in f[:3]] for f in H]; d=[[float(x) for x in f[3:6]] for f in H]
v,r1,r2,tv=lineread([m[0] for m in meta],[m[1] for m in meta],[m[2] for m in meta],ax,[m[3] for m in meta],d)
t=collections.Counter(); ne=[];oe=[]
for i in range(N):
    n=H[i][6:]; o=F[i][1].split(); k=float(v[i])/eps
    t[(n[0],o[0])]+=1
    if n[0]!=o[0]: print('moved',n[0],o[0],'k=%.4g'%k,meta[i][:2])
    for nme,g in (('new',n),('old',o)):
        if g[0]=='A' and k<0: t[nme+' missed']+=1
        if g[0]=='I' and k>0: t[nme+' false two']+=1
    if n[0]=='I'==o[0]:
        f=lambda g:max(abs(float(g[1])-float(r1[i])),abs(float(g[2])-float(r2[i])))
        ne.append(f(n));oe.append(f(o))
print(t); ne=np.array(ne);oe=np.array(oe); print('root err new/old median %.2e %.2e max %.2e %.2e worse %d of %d'%(np.median(ne),np.median(oe),ne.max(),oe.max(),(ne>4*oe+1e-15).sum(),len(ne)))
h=collections.Counter()
for i in range(N):
    k=float(v[i])/eps; g=H[i][6]; 
    if g=='T' and abs(k)>10: h['ray says touch past K eps']+=1; m=max(h['max'],abs(k)); h['max']=m
    if g=='T' and abs(k)>1: h['ray says touch past eps']+=1
    if g=='R' and abs(k)>10: h['ray refuses past K eps']+=1
print(h)
