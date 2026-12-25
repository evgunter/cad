"""near-flush: lattice scenes with each coordinate moved by k eps on some pieces"""
import random,sys,collections
from oracle import *; import gen
from run import go,judge
seed,n=int(sys.argv[1]),int(sys.argv[2]); g=gen.G(seed,'lat'); r=g.r; E=1e-9; S=[];snap={}
while len(S)<n:
    na,nb=r.choice([(1,2),(2,1),(1,3),(2,2)]); op=r.choice('--&'); bs=[g.box(0,4) for _ in range(na+nb)]
    s0=['(b '+' '.join('%g'%x for x in b)+')' for b in bs]; mv=[]
    for b in bs:
        k=r.randrange(6); b=list(b)
        if r.random()<.6: b[k]+=r.choice([-1,1])*r.choice([.5,.9,1.1,2,4,9,11,15,25,40])*E
        mv.append('(b '+' '.join(repr(x) for x in b)+')')
    f=lambda L:'(%s %s %s)'%(op,gen.asm(L[:na]),gen.asm(L[na:]))
    nm='%d'%len(S); S.append((nm,f(mv))); snap[nm]=f(s0)
fn='s/near%d.tsv'%seed; open(fn,'w').write('\n'.join('\t'.join(x) for x in S)+'\n')
bins=sys.argv[3:]; R=[go(b,fn) for b in bins]; T=collections.Counter()
for nm,e in S:
    js=[]
    for q in R:
        j=judge(q[nm],want(snap[nm]))
        if j.startswith('WRONG'):
            j2=judge(q[nm],want(e)); j=j2 if j2.startswith('RIGHT') else j2+'/'+j
        js.append(j)
    T[(e[1],*js)]+=1
    if 'WRONG' in js[0] or (len(js)>1 and js[1].startswith('RIGHT') and not js[0].startswith('RIGHT')): print('**',*js,e,want(e)[:3],want(snap[nm])[:3],R[0][nm][0][:220],sep=' | ')
for k,c in sorted(T.items()): print(c,*k)
