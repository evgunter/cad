import sys,struct
from fractions import Fraction as F
def h(x): return F(struct.unpack('>d',bytes.fromhex(x))[0])
def clip(poly,ax,s,b):
    out=[]
    n=len(poly)
    for i in range(n):
        a,c=poly[i],poly[(i+1)%n]
        fa,fc=s*a[ax]-b,s*c[ax]-b
        if fa<=0: out.append(a)
        if fa*fc<0:
            t=fa/(fa-fc); out.append((a[0]+t*(c[0]-a[0]),a[1]+t*(c[1]-a[1])))
    return out
def shoe(p):
    return sum((p[i][0]*p[(i+1)%len(p)][1]-p[(i+1)%len(p)][0]*p[i][1]) for i in range(len(p)))/2 if p else F(0)
from collections import Counter
C=Counter(); W={}; bad=0
R=Counter()
for l in open(sys.argv[1]):
    f=l.split()
    if not f: continue
    if f[0]=='COV':
        k,tag=f[1],f[2]; u0,u1,v0,v1,lo,hi=map(h,f[3:9])
        t=F(0)
        for lp in f[9].split('|'):
            p=[tuple(map(h,q.split(','))) for q in lp.split(';')]
            for a in ((0,-1,-u0),(0,1,u1),(1,-1,-v0),(1,1,v1)): p=clip(p,*a)
            t+=shoe(p)
        t=abs(t); whole=(u1-u0)*(v1-v0)
        if tag=='N': ok=t==0
        elif tag=='W': ok=t==whole
        else:
            ok=lo<=t<=hi; W[k]=max(W.get(k,0),float((hi-lo)/whole))
        C[k,tag,ok]+=1
        if not ok and bad<8:
            bad+=1; print("BAD",k,tag,float(t),float(lo),float(hi),float(whole),"excess rel",float(max(lo-t,t-hi)/whole) if tag=='P' else float(t/whole))
    elif f[0]=='REACH':
        if f[1]==f[2]: R['degenerate']+=1; continue
        lo,hi,at,m,r=map(h,f[1:6])
        a,b=at-lo,hi-at
        R[lo<=at<hi, (a*a+b*b)/(2*(a+b))<=m, max(a,b)<=r]+=1
for k in sorted(C): print(k,C[k])
print("widest/cell",W); print("reach (in cell, mean ok, reach ok)",dict(R))
