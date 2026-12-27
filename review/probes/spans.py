import sys,random; sys.path.insert(0,'/tmp/claude-0/s/931986972901/scratchpad/n4')
from orc import *
from math import *
import collections
binp=sys.argv[1]; eps=float(sys.argv[2]); N=int(sys.argv[3]); seed=int(sys.argv[4]); random.seed(seed)
def unit(v):
    n=sqrt(sum(x*x for x in v)); return [x/n for x in v]
def rv(): return unit([random.gauss(0,1) for _ in range(3)])
def cross(a,b): return [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
rows=[];meta=[]
for i in range(N):
    ratio=random.choice([1.5,1/1.5,100,.01,10,.1,1.]); a,c=1.,ratio
    if random.random()<.3: a,c=1/ratio,1.
    o=[random.uniform(-1,1) for _ in range(3)]; ax=rv(); u=unit(cross(ax,rv())); w=cross(ax,u)
    v=random.choice([0,pi/2,random.uniform(-1.57,1.57),pi/2-10**random.uniform(-6,-1)]); ph=random.uniform(0,6.28)
    rad=[cos(ph)*u[j]+sin(ph)*w[j] for j in range(3)]
    P=[a*cos(v)*rad[j]+c*sin(v)*ax[j] for j in range(3)]; n=unit([cos(v)/a*rad[j]+sin(v)/c*ax[j] for j in range(3)])
    e=[cos(ph)*w[j]-sin(ph)*u[j] for j in range(3)]; nn=cross(n,e); th=random.uniform(0,pi)
    if random.random()<.4:   # touch, the span ending near its reach
        d=unit([cos(th)*e[j]+sin(th)*nn[j] for j in range(3)]); off=random.uniform(-1,1)*eps
        A=sum(x*x for x in [0]); 
        # curvature along d
        dh=sum(d[j]*ax[j] for j in range(3)); dp=1-dh*dh
        g=hypot(cos(v)/a,sin(v)/c); kap=(dp/a**2+dh*dh/c**2)/g
        r=sqrt(2*random.uniform(0,40)*eps/kap); q=[o[j]+P[j]+n[j]*off+d[j]*r for j in range(3)]; L_=random.choice([1.,r*.3,10*eps])*1.0
        rows.append(f"L {fr([a,c]+o+ax+u+q+d+[0.,max(L_,3*eps)])}"); meta.append((a,c,o,q,'t'))
    else:  # shallow crossing near an end
        s=10**random.uniform(-5,0); f=unit([cos(th)*e[j]+sin(th)*nn[j] for j in range(3)]); sg=random.choice([-1,1])
        d=unit([f[j]*sqrt(1-s*s)+sg*s*n[j] for j in range(3)])
        q=[o[j]+P[j]-d[j]*random.uniform(0,3)*eps/s for j in range(3)]
        rows.append(f"L {fr([a,c]+o+ax+u+q+d+[0.,random.choice([1e-2,1e-1])*min(a,c)])}"); meta.append((a,c,o,q,'x'))
out=run(binp,'review_n4_probe::n4_io',rows,eps,f's{eps}{seed}')
S=[]
for l,r in zip(out,rows):
    f=l.split(); x=r.split(); S.append((f,float(x[-1])))
K=400
A=np.repeat([m[0] for m in meta],K);C=np.repeat([m[1] for m in meta],K)
ax=np.array([[float(x) for x in s[0][:3]] for s in S],L); d=np.array([[float(x) for x in s[0][3:6]] for s in S],L)
q=np.array([m[3] for m in meta],L)-np.array([m[2] for m in meta],L); T=np.array([s[1] for s in S],L)
ts=T[:,None]*np.concatenate([[0],np.geomspace(1e-9,1,K-1)])[None,:]
P=q[:,None,:]+d[:,None,:]*ts[:,:,None]; ax/=np.sqrt((ax*ax).sum(1))[:,None]
H=(P*ax[:,None,:]).sum(2); rr=P-ax[:,None,:]*H[:,:,None]; R=np.sqrt((rr*rr).sum(2))
D=sdist(A,C,R.ravel(),H.ravel()).reshape(len(S),K)/eps
t=collections.Counter()
for i,(f,_) in enumerate(S):
    g=f[6:]; m=meta[i][4]; dmin=float(np.abs(D[i]).min()); sc=(D[i].min()<-1e-6) and (D[i].max()>1e-6); e0=abs(float(D[i][0]))
    tag=g[0]+' '+' '.join(x for x in g[1:] if x[0] in 'xt' and len(x)==2)
    if g[0]=='R': tag='R'
    t[(m,tag)]+=1
    if g[0]=='A' and dmin<1-1e-5: t['BAD apart but within eps']+=1; print('BAD',dmin,rows[i])
    if g[0]=='I' and len(g)==1 and sc: t['BAD crossing unreported']+=1; print('LOST',e0,float(D[i].min()),float(D[i].max()),meta[i][:2],l)
    if m=='x' and g[0]=='I' and 'xi' in g and e0<1: t['end within eps, root Inside']+=1
    if m=='x' and g[0]=='I' and 'xe' in g: t['end root']+=1
for k in sorted(t,key=str): print(k,t[k])
