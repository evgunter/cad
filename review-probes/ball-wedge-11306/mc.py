"""mc.py <scene file> <outputs...>: each op's volume held to a count of points, read off the scene and not off the kernel"""
import sys,re,math,collections,numpy as np
N=1_500_000; rng=np.random.default_rng(7)
def poly(px,pz,pts):
    ins=np.zeros(len(px),bool); n=len(pts)
    for i in range(n):
        (x1,z1),(x2,z2)=pts[i],pts[(i+1)%n]
        if z1==z2: continue
        c=(z1>pz)!=(z2>pz); ins^=c&(px<(x2-x1)*(pz-z1)/(z2-z1)+x1)
    return ins
pol=lambda r,a:(r*math.cos(math.radians(a)),r*math.sin(math.radians(a)))
def make(w,P):
    x,z,y=P; f=lambda i:float(w[i]); k=w[0]; R2=x*x+y*y+z*z
    if k in('ball','balld','ball2','ballh'): return R2<=1
    if k=='shell': return (R2<=1)&(R2>=f(2)**2)
    if k=='sector': return poly(x,z,[pol(f(6),f(2)),pol(f(7),f(2)),pol(f(7),f(3)),pol(f(6),f(3))])&(y>f(4))&(y<f(5))
    if k=='tri': return poly(x,z,[(0,0),pol(f(6),f(2)),pol(f(6),f(3))])&(y>f(4))&(y<f(5))
    if k=='wedge':
        c=pol(f(2),f(3)); n=math.ceil(f(5)/50); o=[c]+[(c[0]+pol(3,f(4)+f(5)*j/n)[0],c[1]+pol(3,f(4)+f(5)*j/n)[1]) for j in range(n+1)]
        return poly(x,z,o)&(y>f(6))&(y<f(7))
    if k=='rod': return ((x-f(3))**2+(z-f(4))**2<f(2)**2)&(y>f(5))&(y<f(6))
    if k=='peg':
        c,s=pol(1,f(3)); al=x*c+z*s; ac=x*(-s)+z*c   # up x along, in (x, azimuth) axes; sign fixed below
        ac=-ac
        # along=(c,-s) in (x,Z); up x along=(-s... ) has X=-s, Z=-c, that is azimuth axis +c
        ac=x*(-s)+z*c
        return ((ac-f(4))**2+(y-f(5))**2<f(2)**2)&(al>f(6))&(al<f(7))
    if k=='slab':
        c,s=pol(1,f(2)); ce,se=pol(1,f(3)); al=x*c+z*s; n=al*ce+y*se-f(4); v=y*ce-al*se; q=x*(-s)+z*c
        return (n>0)&(n<f(7))&(abs(q)<f(5))&(abs(v)<f(6))
    raise SystemExit(k)
res=collections.defaultdict(dict)
for p in sys.argv[2:]:
    for l in open(p,errors='replace'):
        m=re.match(r'R (\S+) (\S+) ok vol=(\S+)',l)
        if m: res[m[1]][m[2]]=float(m[3])
P=tuple(rng.uniform(-1,1,N) for _ in range(3)); cell=8/N; bad=n=0; sc=None
def close():
    global bad,n
    if sc is None or sc[0] not in res: return
    a,t=sc[1]['A'],sc[1]['T']; own=sc[2]
    for op,m in {'Sub_at':a&~t,'Inter_at':a&t,'Inter_ta':a&t}.items():
        if op in res[sc[0]]:
            v=m.sum()*cell; s=max(1e-5,cell*math.sqrt(m.sum()*(1-m.mean()))); n+=1
            if abs(v-res[sc[0]][op])>5*s: bad+=1; print('MC',sc[0],op,'kernel',res[sc[0]][op],'points',round(v,5),'sigma',round(s,5))
for l in open(sys.argv[1]):
    w=l.split()
    if w[0]=='scene': close(); sc=(w[1],{},{}); S={}; skip=not w[1] in res; continue
    if skip: continue
    if w[0] in('sub','union'): S[w[1]]=S[w[2]]&~S[w[3]] if w[0]=='sub' else S[w[2]]|S[w[3]]
    elif w[0] in('mirror','move'): S[w[1]]=S[w[2]]
    elif w[0]=='vol': sc[1][w[1]]=S[w[2]]
    elif w[0][0].isupper(): pass
    else: S[w[1]]=make(w,P)
close(); print('held to points:',n,'off:',bad)
