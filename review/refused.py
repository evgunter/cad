"""What parts for good and is still refused: the lean of the two legs and their bends at the corner.
usage: refused.py FILE [limit]"""
import sys; sys.path.insert(0,__file__.rsplit('/',1)[0])
from judge import *
T=collections.Counter(); ex={}; k=0; lim=int(sys.argv[2]) if len(sys.argv)>2 else 10**9
for l in open(sys.argv[1]):
    c=parse(l)
    if c['tag']!='R' or 'EndOff' in c['new']: continue
    k+=1
    if k>lim: break
    A,B=spans(c); r,w=judge(A,B,c['ends'],c['eps'])
    if r: T[(c['label'],'rightly')]+=1; continue
    eps=c['eps']; kinds=''.join(sorted(s[0] for s in c['sh']))
    fold=''
    if len(c['ends'])==1:
        def out(S,stop):
            t=S.T if stop else 0.
            if S.k=='L': d=S.u; b=0
            elif S.k=='A': d=rot(S.g*t,J(S.u))*S.g; b=S.g/S.r
            else:
                d=S.d1(np.array(t)); s=np.hypot(*d); a=S.d2(np.array(t)); b=(d[0]*a[1]-d[1]*a[0])/s**3; d=d/s
            return (-d,-b) if stop else (d,b)
        (x,k1),(y,k2)=out(A,c['ends'][0][0]=='1'),out(B,c['ends'][0][1]=='1')
        lean=abs(x[0]*y[1]-x[1]*y[0]); fo=x@y>0
        if fo: fold='fold, '+('exempt by the row' if lean**2<40*10*eps*max(abs(k1),abs(k2)) else 'NOT exempt')
        else: fold='runs on'
        info='lean %.2e bends %.3g %.3g apart %.4g eps'%(lean,k1,k2,w)
    else: info='worst %.4g'%w
    why=c['new'].split('"')[1] if '"' in c['new'] else c['new'][:40]
    edge='edge' if w<11 else ('<100' if w<100 else 'far')
    key=(c['label'],kinds,fold,why,edge); T[key]+=1; ex.setdefault(key,(info,c['raw']))
for a,b in sorted(T.items(),key=str): print(b,a,ex.get(a,('',''))[0])
if len(sys.argv)>3:
    for a,(i,r) in ex.items(): print(a,i,'\n  ',r)
