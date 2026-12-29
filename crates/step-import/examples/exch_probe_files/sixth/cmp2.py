import re,collections,glob,os,sys
A,Bs=sys.argv[1],sys.argv[2:]
def load(f):
    o=collections.defaultdict(dict)
    if not os.path.exists(f): return o
    for l in open(f):
        m=re.match(r'ORDER (\S+) (\[.*?\]) (\w+) ?(.*)$',l)
        if m:o[m[1]][m[2]]=(m[3],m[4])
    return o
T={b:collections.Counter() for b in Bs};bad=[];several=set()
for f in sorted(glob.glob(f'pb/{A}_*')):
    n=load(f)
    for c in n:
        if len({x for x in n[c].values() if x[0]!='REFUSED'})>1: several.add(c)
    for b in Bs:
        p=load(f.replace(f'/{A}_',f'/{b}_'));t=collections.Counter()
        for c in n:
            for o,(v,s) in n[c].items():
                q=p.get(c,{}).get(o)
                if q is None: t['-']+=1;continue
                t[q[0]+'>'+v]+=1
                if q[0]!='REFUSED' and v in('REFUSED','PANIC') or q[0]=='right' and v!='right': bad.append((b,c,o,q[0],v,s[:200]))
        if set(t)-{'-'}: T[b]+=t;print(os.path.basename(f),b,dict(t))
for b in T:print(b,sum(v for k,v in T[b].items() if k!='-'),dict(T[b]))
print('bad',len(bad),bad[:10]);print('several tables:',sorted(several))
