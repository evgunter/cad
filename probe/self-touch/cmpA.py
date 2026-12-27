import sys,re,collections
def load(f):
    d={}
    for l in open(f):
        v=l.strip().split(' | ')
        if len(v)<7: continue
        d[v[0]]=[re.sub(r'\d{3,}','#',x.split('=',1)[1]) for x in v[1:7]]
    return d
for fam in sys.argv[3:]:
    o,n=load(f'{sys.argv[1]}-{fam}.txt'),load(f'{sys.argv[2]}-{fam}.txt'); c=collections.Counter(); ex={}
    for k in o.keys()&n.keys():
        for i,(a,b) in enumerate(zip(o[k],n[k])):
            if a!=b: t=(a[:60],b[:60]); c[t]+=1; ex.setdefault(t,(k,i))
    ok=lambda d: sum(x=='ok' for v in d.values() for x in v)
    print('==',fam,len(o),len(n),'ok',ok(o),'->',ok(n),'WRONG',sum('WRONG' in x for v in n.values() for x in v),'lost',sum(m for t,m in c.items() if t[0]=='ok'))
    for t,m in c.most_common(12): print('  ',m,*t,'e.g.',ex[t])
