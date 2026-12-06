import os, re, sys, collections
ROOTS=['crates/geom-core/src','crates/geom/src','crates/geom-brep/src','crates/topo/src','crates/editor-core/src']
defs={}  # name -> (file, generic params str, body, kind)
src_all={}
hdr=re.compile(r'(?:pub(?:\([^)]*\))?\s+)?(struct|enum)\s+(\w+)\s*<([^{;]*?)>\s*(?:where[^{;]*)?([{(;])',re.S)
def block(s,i,open_c):
    close={'{':'}','(':')'}[open_c]; d=0
    for j in range(i,len(s)):
        if s[j]==open_c: d+=1
        elif s[j]==close:
            d-=1
            if d==0: return s[i:j+1]
    return s[i:]
for r in ROOTS:
    for dp,_,fs in os.walk(r):
        if '/tests' in dp: continue
        for f in fs:
            if not f.endswith('.rs') or f.endswith('_tests.rs') or 'probe' in f: continue
            p=os.path.join(dp,f); s=open(p).read(); src_all[p]=s
            s2=re.sub(r'//[^\n]*','',s)
            for m in hdr.finditer(s2):
                kind,name,gen,oc=m.groups()
                if oc==';': continue
                body=block(s2,m.end()-1,oc)
                gp=[g.strip().split(':')[0].strip() for g in gen.split(',') if g.strip() and not g.strip().startswith("'") and not g.strip().startswith('const')]
                if name not in defs: defs[name]=(p,gp,body,kind)
def scalar_params(name):
    return defs[name][1] if name in defs else []
# which types carry a scalar: transitively
def refs(name):
    p,gp,body,kind=defs[name]
    ids=set(re.findall(r'\b([A-Z]\w*)\s*<',body))
    direct = any(re.search(r'(?<![\w])%s(?![\w])'%g, re.sub(r'\b[A-Z]\w*\s*<','',body)) for g in gp if len(g)==1)
    return ids, direct
reach=set(); order=[]
start=sys.argv[1:] or ['Body']
stack=list(start)
while stack:
    n=stack.pop()
    if n in reach or n not in defs: continue
    reach.add(n); order.append(n)
    ids,_=refs(n)
    for i in ids:
        if i in defs and i not in reach: stack.append(i)
# classify
mapped=set()
alltext='\n'.join(src_all.values())
for n in reach:
    if re.search(r'impl<[^>]*>\s+(?:[\w:]+::)?%s<T>\s*\{[^}]*?fn (map_scalar|lifted|map_values|view)'%n, alltext, re.S): mapped.add(n)
for line in re.findall(r'^\s*(\w+Values?):\s*([\w:]+)', alltext, re.M):
    pass
print("reachable scalar-generic types from",start,":",len(reach))
rows=[]
for n in sorted(reach):
    p,gp,body,kind=defs[n]
    ids,direct=refs(n)
    carries = direct or any(i in reach for i in ids)
    priv = bool(re.search(r'(^|\n)\s*(?!pub)[a-z_]+\s*:', body)) if kind=='struct' else False
    role = 'certificate' if re.search('Certif|Witness|Admit|Facts|Sign|Kept|Record',n) else ('cache' if re.search('Cache|Support|Memo|Hull|Window|Reading',n) else '')
    rows.append((n,kind,os.path.relpath(p).split('/src/')[0].split('/')[-1],direct,priv,n in mapped,role))
for r in rows: print("%-28s %-6s %-10s direct_T=%-5s private_fields=%-5s map=%-5s %s"%r)
# covered: everything reachable from a mapped root (its map_scalar walks it)
cov=set(); st=[n for n in reach if n in mapped]
while st:
    n=st.pop()
    if n in cov or n not in defs: continue
    cov.add(n); ids,_=refs(n); st+= [i for i in ids if i in defs]
gap=sorted(reach-cov)
print("\nCOVERED by an existing scalar map (reachable from a mapped root):",len(cov&reach)); print("  ",", ".join(sorted(cov&reach)))
print("NOT COVERED:",len(gap))
byk=collections.defaultdict(list)
for n in gap:
    p,gp,body,kind=defs[n]
    crate=p.split('/src/')[0].split('/')[-1]
    priv = kind=='struct' and bool(re.search(r'(^|\n)\s*(?!pub)[a-z_]+\s*:', body))
    role = 'certificate/witness' if re.search('Certif|Witness|Evidence|Turn|Held',n) else ('cache/support' if re.search('Cache|Support|SharedRow|Window|SubRange',n) else ('linalg value (pub fields)' if crate=='geom-core' and not priv else ('record type, private fields' if priv else 'record type, pub fields/enum')))
    byk[role].append(f"{n}({crate})")
for k,v in byk.items(): print("  %-28s %2d: %s"%(k,len(v),", ".join(v)))
