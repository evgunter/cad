"""order of an n-ary union: every order of 3 members (or 6 of 24)"""
import sys,itertools,collections
import gen
from uni import cls,J
from run import go
from oracle import *
seed,n,mode,shape=int(sys.argv[1]),int(sys.argv[2]),sys.argv[3],sys.argv[4]=='1'
g=gen.G(seed,mode); L=[];Q={}
while len(Q)<n:
    sz=g.r.choice([[1,1,2],[1,2,2],[1,1,3],[1,1,1,2]]); M=[gen.asm(g.side(k,shape)) for k in sz]
    ps=list(itertools.permutations(M)); g.r.shuffle(ps); nm=str(len(Q)); Q[nm]=[]
    for j,p in enumerate(ps[:6]):
        e='(nu %s)'%' '.join(p); L.append('%s/%d\t%s'%(nm,j,e)); Q[nm].append((nm+'/%d'%j,e))
fn='s/permu%s%d-%d.tsv'%(mode,shape,seed); open(fn,'w').write('\n'.join(L)+'\n'); R=go(sys.argv[5],fn); T=collections.Counter()
for nm,G in Q.items():
    k,w=cls(G[0][1]); js=[J(R.get(x),w) for x,_ in G]; s=set(js)
    r='all '+('RIGHT' if s=={'RIGHT'} else 'refuse') if len(s)==1 or 'RIGHT' not in s and not any(x.startswith('WR') for x in s) else 'MIXED' if not any(x.startswith('WR') for x in s) else 'WRONG'
    T[k,r]+=1
    if r=='WRONG' or r=='MIXED' or (k=='MUST' and 'RIGHT' in s):
        print(r,k,w); seen=set()
        for (x,e),y in zip(G,js):
            if y not in seen: seen.add(y); print('   ',y,e,R[x][0][:150])
print(T)
