import json,sys,collections
B,H=(json.load(open(f'{sys.argv[3]}/{w}_{sys.argv[1]}.json')) for w in 'bh'); C=collections.Counter(); show=collections.defaultdict(list)
f=lambda r:'ERR' if 'ERR' in r else 'empty' if 'empty' in r else (tuple(r['fev']),r['nh'],sum(r['ties']))
for k in H:
    if k not in B: C['no base']+=1; continue
    h,b=H[k],B[k]; x,y=f(b),f(h)
    if 'TIMEOUT' in (b.get('ERR'),h.get('ERR')): C['timeout']+=1; continue
    t='same' if x==y else 'LOST' if y=='ERR' else 'gain' if x=='ERR' else 'other cells' if x[0]!=y[0] else 'other names'
    C[t]+=1
    if t not in('same',): show[t].append((k,x if x!='ERR' else '',y if y!='ERR' else h['ERR'][-190:]))
    if x!='ERR' and y!='ERR' and 'v' in h and (abs(float(h['v'])-float(b['v']))>1e-6 or h['ok'] is not True or not h['wt']): print('BAD',k,h['v'],b['v'],h['ok'],h['wt'])
for t,l in show.items():
    print('##',t,len(l)); [print('  ',*z) for z in l[:int(sys.argv[2])]]
print(dict(C))
def orders(D):
    g=collections.defaultdict(set)
    for k,v in D.items():
        if '@' in k and v.get('ERR')!='TIMEOUT': g[k.split('@')[0]].add(f(v))
    return {q for q,s in g.items() if len(s)>1}
o,p=orders(H),orders(B); print('turn on order: head',len(o),'main',len(p),'; new',sorted(o-p),'; still',sorted(o&p))
