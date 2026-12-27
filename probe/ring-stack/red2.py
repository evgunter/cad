from red import parse,build,rot
from mini import *
import mini
D=docs()
ps,slab,z=parse(D['w2036v0'])
for m in(2,3,4):
    o={}; 
    for c in itertools.combinations(range(len(ps)),m):
        for n,p in enumerate(itertools.permutations(c)):
            if m==4 and n%2: continue
            for t in(0,1,2):
                o['%s_%d'%(''.join(map(str,p)),t)]=build([rot(ps[i],t) for i in p],slab,z)
    x=run('stack',o); g=collections.defaultdict(lambda:collections.defaultdict(list))
    for k,v in x.items(): g[''.join(sorted(k.split('_')[0]))][v].append(k)
    print(m,{k:{a:(len(b),b[:4]) for a,b in v.items()} for k,v in g.items() if len(v)>1})
def fails(w,ds):
    run(w,ds); A=d('/tmp/mini.out'); return {k.split()[0]:next((l.split('FAILS')[1][:200] for l in ls if 'FAILS' in l),'ok' if not any('PANIC' in l for l in ls) else 'PANIC') for k,ls in A.items() if k.strip()}
M='descends from none'
for q in('w2070','w14'):
    ps,slab,z=parse(D[q+'v0'])
    def un(ps): b=build(ps,slab,z); return b[:-1] # unions only
    good=lambda q_: M in fails('main',{'a':un(q_)}).get('a','')
    ch=True
    while ch:
        ch=False
        for i in range(len(ps)):
            r=ps[:i]+ps[i+1:]
            if len(r)>1 and good(r): ps=r; ch=True; break
    print('==',q); print('\n'.join(ps)); o={''.join(map(str,p)):un([ps[i] for i in p]) for p in itertools.permutations(range(len(ps)))}
    for w in('main','stack'): 
        c=collections.defaultdict(list); [c[v].append(k) for k,v in fails(w,o).items()]; print(w,{k[-150:]:(len(v),v[:6]) for k,v in c.items()})
