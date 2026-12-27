from red import parse,build,rot
from mini import *
D=docs()
for q,idx in(('w2036',(0,3,5)),('w269',None)):
    ps,slab,z=parse(D[q+'v0'])
    if idx is None: idx=[i for i,p in enumerate(ps) if p.split()[1:3] in(['1.5','1.75'],['1.125','1.875'],['1.375','2.25'])]
    ps=[ps[i] for i in idx]; print(q); print('\n'.join('abc'[i]+' '+p for i,p in enumerate(ps)))
    o={}
    for p in itertools.permutations(range(3)):
        for t in itertools.product(range(3),repeat=3): o[''.join('abc'[i] for i in p)+'_'+''.join(map(str,t))]=build([rot(ps[i],t[i]) for i in p],slab,z)
    for w in('main','stack'):
        x=run(w,o); c=collections.defaultdict(collections.Counter)
        for k,v in x.items(): c[k[:3]][v]+=1
        print(w,{k:dict(v) for k,v in c.items()}); m=[k for k in x if len(c[k[:3]])>1 and x[k]=='--']; print('  ',m[:30])
        if q=='w269' or w=='stack':
            A=d('/tmp/mini.out'); 
            for k in ('abc_000','acb_000'): 
                y=last(A[[t for t in A if t.startswith(k)][0]])
                for f,n in y[0].items(): print('  ',k,sorted(f),n[-10:] , re.findall(r'Borders\(.*',n)[:1] and re.sub(r'StableName|RecipeNodeId|VarId','',re.findall(r'Fragment\(Borders.*',n)[0])[:260])
