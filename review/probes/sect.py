import sys,random; sys.path.insert(0,'/tmp/claude-0/s/931986972901/scratchpad/n4')
from orc import *
from math import *
import mpmath as mp, collections
mp.mp.dps=50
binp=sys.argv[1]; eps=float(sys.argv[2]); mode=sys.argv[3]; N=int(sys.argv[4]); far=float(sys.argv[5]); seed=int(sys.argv[6])
random.seed(seed)
def unit(v):
    n=sqrt(sum(x*x for x in v)); return [x/n for x in v]
def rv(): return unit([random.gauss(0,1) for _ in range(3)])
def cross(a,b): return [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
rows=[];meta=[]
while len(rows)<N:
    size=10**random.uniform(-3,3) if eps<1e-8 else 10**random.uniform(-2,3)
    ratio=random.choice([1.5,1/1.5,100,.01,10,.1,1+1e-9,1+1e-6,1.0,10**random.uniform(-2,2)])
    a,c=size,size*ratio
    if max(a,c)>1000: a/=100;c/=100
    if min(a,c)<30*eps: continue
    o=[random.uniform(-far,far) for _ in range(3)]
    ax=rv(); u=unit(cross(ax,rv()))
    kd=random.choice(['near','in','deep'])
    part=random.uniform(-1,1)
    th=random.choice([0,pi/2,pi,random.uniform(0,pi),10**random.uniform(-7,-1),pi/2-10**random.uniform(-7,-1),'rim'])
    if th=='rim': th=random.choice([.5,.9,.99,1.01,1.1,3,9,11,30])*eps/(a*sqrt(1-part*part)); th=min(th,1.5)
    if random.random()<.3: th=pi-th
    n=unit([cos(th)*ax[j]+sin(th)*u[j] for j in range(3)])
    h=hypot(a*sin(th),c*cos(th))
    s=random.choice([-1,1])
    if kd=='near': d=s*(h-random.choice([-20,-12,-11.5,-8,-2,-1.2,-.9,0,.9,1.2,2,8,11.5,12,20,random.uniform(-20,20)])*eps)
    elif kd=='in': d=h*part
    else: d=s*h*(1-10**random.uniform(-8,0))
    t1=unit(cross(n,rv())); sh=random.choice([0,1,3])*max(a,c)
    pt=[o[j]+n[j]*d+t1[j]*sh for j in range(3)]
    rows.append(f"{mode} {fr([a,c]+o+ax+u+pt+n+t1)}"); meta.append((a,c,o,pt))
out=run(binp,'review_n4_probe::n4_io',rows,eps,f'sec{mode}{eps}{seed}')
tab=collections.Counter(); bad=[]; worst=collections.defaultdict(float)
M=mp.mpf
def dot(x,y): return mp.fsum(p*q for p,q in zip(x,y))
def mv(x): return [M(float(t)) for t in x]
Pa=[];idx=[]
for i,l in enumerate(out):
    f=l.split(); a,c,o,pt=meta[i]; g=f[6]
    if g=='PANIC': bad.append(('panic',i,meta[i]));continue
    ax=mv(f[:3]); n=mv(f[3:6]); na=mp.sqrt(dot(ax,ax)); nn=mp.sqrt(dot(n,n)); ax=[x/na for x in ax]; n=[x/nn for x in n]
    a_,c_=M(a),M(c); O=mv(o); P=mv(pt)
    d=dot(n,[p-q for p,q in zip(P,O)]); up=dot(n,ax); sn2=max(1-up*up,M(0))
    h=mp.sqrt(a_**2*sn2+c_**2*up**2); gap=h-abs(d); k=float(gap/M(eps))
    scale=max(a,c)+max(map(abs,o))+max(map(abs,pt)); sl=4e-16*scale/eps
    rim=float(mp.sqrt(sn2)*a_*mp.sqrt(max(gap*(h+abs(d)),M(0)))/h/M(eps)) if gap>0 else 0
    want='E' if k<-10 else 'U' if (-10<k<-1 or 1<k<10) else 'T' if abs(k)<1 else ('P' if rim<=1 else 'A')
    near=min(abs(abs(k)-1),abs(abs(k)-10))<sl+1e-6 or (k>10 and abs(rim-1)<1e-3+sl*3)
    tab[(want,g)]+=1
    if want[0]!=g[0] and not near: bad.append(('class %s %s'%(want,g),k,rim,meta[i],i)); continue
    if g[0] in 'PA' :
        z=[float(x) for x in f[7:]]
        if mode=='SI':
            kk=mp.sqrt(gap*(h+abs(d)))/h; lev=a_*kk; stp=a_*c_*kk/h
            if g[0]=='P': zz=d/up; ctr=[O[j]+ax[j]*zz for j in range(3)]; lev=a_*mp.sqrt((c_-abs(zz))*(c_+abs(zz)))/c_; stp=lev
            else:
                S2n=[a_**2*(n[j]-ax[j]*up)+c_**2*ax[j]*up for j in range(3)]; ctr=[O[j]+S2n[j]*d/h**2 for j in range(3)]
                if g[1]=='C': stp=lev
            for nm,x,lo,hi in [('ctr',ctr[j],z[2*j],z[2*j+1]) for j in range(3)]+[('su',lev,z[18],z[19]),('sv',stp,z[20],z[21])]:
                miss=float(max(M(lo)-x,x-M(hi),M(0)))/scale; worst[g+nm+'miss']=max(worst[g+nm+'miss'],miss); worst[g+nm+'wide']=max(worst[g+nm+'wide'],(hi-lo)/scale)
        if mode=='S':
            cc,u_,w_=z[0:6:2],z[6:12:2],z[12:18:2]; su,sv=z[18],z[20]
            s_max=0
            for t in range(16):
                q=[M(cc[j])+M(su)*mp.cos(t*mp.pi/8)*M(u_[j])+M(sv)*mp.sin(t*mp.pi/8)*M(w_[j])-O[j] for j in range(3)]
                pl=abs(dot(q,n)-d); H=dot(q,ax); R=mp.sqrt(max(dot(q,q)-H*H,M(0)))
                Pa.append((a,c,R,H)); idx.append((i,g,float(pl),scale,rim,k))
            if g[1]=='L' and abs(su-sv)<eps*(1-1e-6): bad.append(('equal ellipse',su-sv,meta[i],i))
            if g=='AC' :
                kk=mp.sqrt(gap*(h+abs(d)))/h; df=abs(a_*kk-a_*c_*kk/h)/M(eps)
                if df>1.001+sl: bad.append(('circle for ellipse',float(df),meta[i],i))
if Pa:
    A=np.array([[L(mp.nstr(M(x),25)) for x in r] for r in Pa]); D=np.abs(sdist(A[:,0],A[:,1],A[:,2],A[:,3]))
    seen=set()
    for (i,g,pl,scale,rim,k),dd in zip(idx,D):
        dd=float(dd); allow=(eps if g in('PC','AC') else 0)
        e=max(pl-allow,dd-allow)/scale
        worst[g]=max(worst[g],e)
        if e>2e-15 and i not in seen: seen.add(i); bad.append(('off %s plane %.2e egg %.2e'%(g,pl,dd),e,k,rim,meta[i],i))
for k in sorted(tab): print(k,tab[k])
print(len(out),'bad',len(bad),dict(worst)); print(collections.Counter(b[0].split()[0] for b in bad))
for b in bad[:12]: print(b)
