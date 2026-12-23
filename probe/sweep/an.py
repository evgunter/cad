import re,sys,collections
S=open(sys.argv[1]).read().split('#### ')[1:]; n=0; inc=collections.Counter(); paths=collections.Counter()
for s in S:
    st=[t for t in s.split('\nThread ') if 'zz_sweep::one' in t]
    if not st: continue
    n+=1; fr=[]
    for m in re.finditer(r'^#\d+\s+(?:0x[0-9a-f]+ in )?(.*?) \(',st[0],re.M):
        f=m[1]
        for _ in range(8): f2=re.sub(r'<[^<>]*>','',f); f=f2 if f2!=f else f
        f=re.sub(r'::h[0-9a-f]{16}$','',f); fr.append(f)
    fr=[f for f in fr if re.match(r'^(topo|geom|geom_brep|geom_core|editor_core|sweep|profile)\b',f) or re.search(r'(topo|geom_core|geom_brep|geom)::',f)]
    for f in set(fr): inc[f]+=1
print('samples',n)
for f,c in inc.most_common(int(sys.argv[2]) if len(sys.argv)>2 else 70):
    if c<n: print(f'{100*c/n:5.0f}%',f[:120])
