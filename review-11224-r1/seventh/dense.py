import sys; sys.path[:]=[p for p in sys.path if p]
import numpy as np
from fractions import Fraction as F
def basis(U,p,j,t,n):
    N=[0.0]*(p+1); N[0]=1.0; L=[0]*(p+1); R=[0]*(p+1)
    for d in range(1,p+1):
        L[d]=t-U[j+1-d]; R[d]=U[j+d]-t; s=0.0
        for r in range(d):
            q=N[r]/(R[r+1]+L[d-r]); N[r]=s+R[r+1]*q; s=L[d-r]*q
        N[d]=s
    return j-p,N
def row(U,n,t):
    j=max(3,min(n-1,int(np.searchsorted(U,t,side='right'))-1)); f,N=basis(U,3,j,t,n); r=np.zeros(n); r[f:f+4]=N; return r
def knots(t,kind):
    n=len(t)
    inn=list(t[2:n-2]) if kind=='at' else [sum(t[j+1:j+4])/3 for j in range(n-4)]
    return np.array([0.]*4+inn+[1.]*4)
def look(t,kind):
    n=len(t); U=knots(t,kind); A=np.array([row(U,n,x) for x in t]); Ai=np.linalg.inv(A)
    leb=0; per=[]
    for a,b in zip(t,t[1:]):
        m=max(np.abs(row(U,n,a+(b-a)*s)@Ai).sum() for s in np.linspace(.03,.97,33)); per.append(m)
    # x^4's miss against h^4 of the gap
    return np.abs(Ai).sum(1).max(),max(per),per
def gaps(g): t=np.concatenate([[0],np.cumsum(g)]); return t/t[-1]
rng=np.random.default_rng(1)
print("inverse's norm / Lebesgue constant, worst of 4000 draws; ratio = widest gap ratio allowed")
for n in (4,5,6,12,60):
  for lim in (2,10,1e3,1e6):
    w={'at':(0,0),'avg':(0,0)}
    for _ in range(4000 if n<12 else 400):
        t=gaps(10**(rng.random(n-1)*np.log10(lim)))
        for k in w:
            c,l,_p=look(t,k); w[k]=(max(w[k][0],c),max(w[k][1],l))
    print(n,'%.0e'%lim,{k:'%.2g / %.2g'%v for k,v in w.items()})
print('a march out of a node: doubling 14 times, then a step x40, then even')
g=[2.0**i for i in range(14)]+[2**13*40.]*12
for k in('at','avg'): c,l,p=look(gaps(g),k); print(k,'%.2g'%c,['%.2g'%x for x in p])
