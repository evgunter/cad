import re,collections,sys
def load(f):
    d={}
    for l in open(f):
        m=re.match(r'(.*?@\d+) n\d+ (.*)',l)
        if m: d[m[1]]=m[2]
    return d
m,h=load(sys.argv[1]),load(sys.argv[2])
def s(v):
    if v.startswith('ERR'):
        g=re.search(r'gap: (\w+)',v); f=re.search(r'findings: \[(\w+)',v); return 'ERR '+(g[1] if g else f[1] if f else v[4:22])
    return 'BODY'+(' wrongcount' if 'WRONGCOUNT' in v else '')+(' VOLBAD' if 'VOLBAD' in v else '')+(' HOMES' if 'HOMES' in v else '')+(' g!' if 'g REF' in v else '')+(' UNREC' if 'UNREC' in v else '')
c=collections.Counter(); ex=collections.defaultdict(list)
for k in m:
    if k in h:
        step=re.sub(r'^.*?/','',k).split('@')[0] if '/' in k else ''
        a,b=s(m[k]),s(h[k]); same=re.sub('3. \w+','',m[k])==re.sub('3. \w+','',h[k])
        key=(a,b+('' if same or a[:3]=='ERR' or b[:3]=='ERR' else ' (differs)')); c[key]+=1; ex[key].append(k)
for k,v in c.most_common(): 
    kinds=collections.Counter(re.sub(r'^\d+/','',e.split('@')[0]) for e in ex[k]) if '/' in ex[k][0] else ''
    print(v,k,dict(kinds) if k[0]!=k[1] or 'wrong' in k[1] else '',ex[k][:3] if k[0]!=k[1] or 'wrong' in k[1] else '')
