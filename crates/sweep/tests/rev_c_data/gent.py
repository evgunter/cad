"""targets/meets whose own solids do not share material (touch, flush, in a cavity), or share it outside the other's box"""
import sys
import gen
from oracle import *
seed,n,mode,shape,k=int(sys.argv[1]),int(sys.argv[2]),sys.argv[3],sys.argv[4]=='1',sys.argv[5]
g=gen.G(seed,mode); i=0
import itertools
def ok(P,other):
    e=parse(toks('(+ %s)'%' '.join(P+other))); G=Grid(e); s=[G.ev(x) for x in e[1:]]
    if any(len(x)!=1 for x in s): return False
    A=[x[0] for x in s[:len(P)]]; ov=False
    bb=[]
    for x in s[len(P):]:
        c=x[0]; bb.append([(min(a[j] for a in c),max(a[j] for a in c)) for j in range(3)])
    for p,q in itertools.combinations(A,2):
        sh=p&q
        if k=='touch' and sh: return False
        if k=='out' and any(any(all(lo<=a[j]<=hi for j,(lo,hi) in enumerate(b)) for b in bb) for a in sh): return False
        ov|=bool(sh)
    return ov or k=='touch'
while i<n:
    na,nb=g.r.choice([(2,1),(2,2),(3,1),(2,3),(4,1)]); op=g.r.choice('--&')
    A=g.side(na,shape); B=g.side(nb,shape and g.r.random()<.5)
    try:
        if not ok(A,B) or (op=='&' and nb>1 and not ok(B,A)): continue
    except Exception as x: continue
    if op=='&' and g.r.random()<.5: A,B=B,A
    print('%s%s%s%d-%d\t(%s %s %s)'%(k,mode,shape,seed,i,op,gen.asm(A),gen.asm(B))); i+=1
