import re,sys,collections
S=open(sys.argv[1]).read().split('#### ')[1:]; key=sys.argv[2]; C=collections.Counter(); n=0
for s in S:
    st=[t for t in s.split('\nThread ') if 'zz_sweep::one' in t]
    if not st: continue
    n+=1; fr=[]
    for m in re.finditer(r'^#\d+\s+(?:0x[0-9a-f]+ in )?(.*?) \(',st[0],re.M):
        f=m[1]
        for _ in range(9): f=re.sub(r'<[^<>]*>','',f)
        f=re.sub(r'(::)+','::',f).strip(':'); fr.append(f)
    i=next((i for i,f in enumerate(fr) if f.endswith(key)),None)
    if i is None: C['(outside)']+=1; continue
    ch=[f for f in fr[:i][::-1] if re.match(r'^(topo|geom_brep|geom|geom_core|sweep)::',f) and 'closure' not in f and 'k_stats' not in f][:int(sys.argv[3])]
    C[' > '.join(x.replace('topo::','') for x in ch)]+=1
print(n)
for k,c in C.most_common(18): print(f'{100*c/n:4.0f}%',k[:230])
