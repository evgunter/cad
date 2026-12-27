import sys; sys.path.insert(0,'/root/.local/share/cad-work/ovoid/rev-d2/review')
from judge import *
T=collections.Counter(); ex=[]; ok=collections.Counter()
lim=int(sys.argv[2]); seen=0
def bend(S,stop):
    t=S.T if stop else 0.
    if S.k=='L': return S.u*(-1 if stop else 1),0.
    if S.k=='A': d=rot(S.g*t,J(S.u))*S.g; b=S.g/S.r
    else:
        d=S.d1(np.array(t)); s=np.hypot(*d); a=S.d2(np.array(t)); b=(d[0]*a[1]-d[1]*a[0])/s**3; d=d/s
    return (-d,-b) if stop else (d,b)
for l in open(sys.argv[1]):
    f=l.rstrip().split('|'); 
    if f[0]!='SM': continue
    seen+=1
    if seen>lim: break
    eps=h(f[1]); sh=[]
    for s in f[2].split(';'): w=s.split(); sh.append((w[0],[h(x) for x in w[1:]]))
    v=np.array(sh[0][1][2:4]); A,B=Span(sh[0],v),Span(sh[1],v)
    (x,k1),(y,k2)=bend(A,True),bend(B,False); fold='fold' if x@y>0 else 'on'
    r,w=judge(A,B,['10'],eps); what='+'.join(sorted({a[0] for a in r})) or 'parts'
    rad=min(1/abs(k1),1/abs(k2) if k2 else 9e9)/eps; rel=abs(k1-k2 if fold=='fold' else k1+k2)/max(abs(k1),abs(k2))
    bad='radius<1000e' if rad<1000 else 'radius>1000e'
    alike='alike' if rel<1e-2 else 'apart by 1%+' 
    key=(fold,sh[1][0],what,bad,alike,f[3].split('"')[1] if '"' in f[3] else f[3][:20]); T[key]+=1
    if what=='parts' and T[key]<=2: ex.append((key,'bends %.4g %.4g rad/eps %.3g far %.3g eps'%(k1,k2,rad,w),[(s[0],['%.8g'%x for x in s[1]]) for s in sh[:2]]))
for a,b in sorted(T.items()): print(b,a)
for e in ex: print(*e,sep='\n   ')
