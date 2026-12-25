"""order independence: perm.py seed n mode shape"""
import sys,itertools,random,re,collections
from run import go
import gen
seed,n,mode,shape=int(sys.argv[1]),int(sys.argv[2]),sys.argv[3],sys.argv[4]=='1'
g=gen.G(seed,mode); L=[];groups={}
for i in range(n):
    na,nb=g.r.choice([(1,3),(1,3),(1,4),(2,2),(3,1),(2,3)]); A=g.side(na,shape); B=g.side(nb,shape); op=g.r.choice('---&')
    pa=list(itertools.permutations(A)); pb=list(itertools.permutations(B)); combos=[(a,b) for a in pa for b in pb]; g.r.shuffle(combos)
    nm='%d'%i; groups[nm]=[]
    for j,(a,b) in enumerate(combos[:6]):
        e='(%s %s %s)'%(op,gen.asm(a),gen.asm(b)); L.append('%s/%d\t%s'%(nm,j,e)); groups[nm].append((nm+'/%d'%j,e))
fn='s/perm%s%d-%d.tsv'%(mode,shape,seed); open(fn,'w').write('\n'.join(L)+'\n'); R=go('head',fn); T=collections.Counter()
def key(x):
    m=re.match(r'OK n=(\d+) sh=\[(.*?)\] v=(\S+) a=(\S+)',x)
    return ('OK',m[1],tuple(sorted(m[2].split(','))),round(float(m[3]),4),round(float(m[4]),3)) if m else (re.split(r'[|{ (]',x[4:])[0],)
for nm,G in groups.items():
    ks=[key(R[k][0]) for k,_ in G]; s=set(ks)
    c='same' if len(s)==1 else 'two refusals' if all(k[0]!='OK' for k in s) else 'BUILD/REFUSE' if len([k for k in s if k[0]=='OK'])==1 else 'TWO ANSWERS'
    T[c]+=1
    if c in('BUILD/REFUSE','TWO ANSWERS'):
        print('**',c); seen=set()
        for (k,e),x in zip(G,ks):
            if x not in seen: seen.add(x); print('   ',e,R[k][0][:230])
print(T)
