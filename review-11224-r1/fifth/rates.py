import sys,struct
from fractions import Fraction as F
from bisect import bisect_right
def fl(s): return [struct.unpack('>d',bytes.fromhex(x.zfill(16)))[0] for x in s.split(',')]
def boor(p,U,C,j,t):
    d=[C[j-p+i] for i in range(p+1)]
    for r in range(1,p+1):
        for i in range(p,r-1,-1):
            a=(t-U[j-p+i])/(U[j+1+i-r]-U[j-p+i]); d[i]=(1-a)*d[i-1]+a*d[i]
    return d[p]
def der(p,U,C,j,t): # exact derivative via differenced net
    D=[(p*(C[i+1]-C[i])/(U[i+p+1]-U[i+1]) if U[i+p+1]>U[i+1] else F(0)) for i in range(len(C)-1)]
    return boor(p-1,U[1:-1],D,j-1,t)
from collections import Counter
n=Counter(); worst={'f':(0,),'i':(0,)}; wid=[]
for l in open(sys.argv[1]):
    p=l.split()
    if p[0]=='X': n['refused '+' '.join(p[4:])[:90]]+=1; continue
    if p[0]!='R': continue
    k=int(p[1]); U,X,Y,W,E,f,i=[fl(s) for s in p[2:]]
    U=[F(x) for x in U]; W=[F(x) for x in W]; X=[F(x) for x in X]; Y=[F(x) for x in Y]; a,b=map(F,E)
    pts=set()
    cuts=[a]+sorted({u for u in U if a<u<b})+[b]
    ulp=E[1]-E[0]<1e-12
    for c,d in zip(cuts,cuts[1:]):
        for s in range(0,5): pts.add((c+(d-c)*F(s,4),c,d))
    lo=[None]*2; hi=[None]*2
    for t,c,d in pts:
        j=bisect_right(U,c)-1
        w=boor(k,U,W,j,t); dw=der(k,U,W,j,t)
        for ax,Q in ((0,X),(1,Y)):
            H=[q*z for q,z in zip(Q,W)]
            v=(der(k,U,H,j,t)*w-boor(k,U,H,j,t)*dw)/(w*w)
            lo[ax]=v if lo[ax] is None else min(lo[ax],v); hi[ax]=v if hi[ax] is None else max(hi[ax],v)
    kind=('ulp' if ulp else 'long')+(' rat' if len(set(W))>1 else ' poly')
    n[kind]+=1
    for name,B in (('f',f),('i',i)):
        for ax in (0,1):
            out=max(F(B[2*ax])-lo[ax],hi[ax]-F(B[2*ax+1]))
            sc=max(abs(lo[ax]),abs(hi[ax]),F(1,10**6))
            if out>0:
                n[kind+' '+name+' OUTSIDE']+=1
                r=float(out/sc)
                if r>worst[name][0]: worst[name]=(r,kind,k,E,B[2*ax:2*ax+2],float(lo[ax]),float(hi[ax]))
    if ulp: wid.append(max(float(F(i[1])-F(i[0])-(hi[0]-lo[0])),0)/float(max(abs(lo[0]),abs(hi[0]),F(1,10**6))))
for a,b in sorted(n.items()): print(b,a)
print(worst); wid.sort(); print('ulp rel excess width median/90/max',wid[len(wid)//2],wid[9*len(wid)//10],wid[-1])
