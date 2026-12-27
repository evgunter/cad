import sys; sys.path.insert(0,'/root/.local/share/cad-work/ovoid/rev-d2/review')
from mpj import *
# signed height of points of one span off the other's carrier, 50 digits, along distance from the corner
def side(S,p):
    if S.k=='L': return ((p-S.a)*mp.conj(S.u)).imag
    if S.k=='A': return abs(p-S.c)-S.r
    l=(p-S.c)*mp.conj(S.e); x,y=l.real/S.p,l.imag/S.q
    F=x*x+y*y-1; g=2*mp.hypot(l.real/S.p**2,l.imag/S.q**2); return F/g
for l in open(sys.argv[1]):
    c=parse(l.strip()); e=M(c['eps']); S=[S50(s) for s in c['sh']]; x,y=c['ends'][0]
    ends=[[abs(s.at(M(0))-s.a)/e,abs(s.at(s.T)-s.b)/e] for s in S]
    print(c['label'],'carrier ends off stored, zeros',[[float('%.3g'%float(v)) for v in r] for r in ends])
    for w in (0,1):
        X,O=S[w],S[1-w]; at=x if w==0 else y; v=X.at(X.T if at=='1' else M(0)); prev=None; out=[]
        for k in range(0,241):
            s=X.T*mp.power(10,M(-14)+M(14)*k/240); t=X.T-s if at=='1' else s
            p=X.at(t); h=side(O,p)/e; d=abs(p-v)/e
            if prev is not None and mp.sign(h)!=mp.sign(prev[0]): out.append(('side changes near %.4g zeros on'%float(d),'most between %.3g'%best))
            if prev is None or mp.sign(h)!=mp.sign(prev[0]): best=0
            best=max(best,abs(float(h))) if d<1e7 else best; prev=(h,d)
        print('  span',w,out)
