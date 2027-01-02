import sys,re,collections
def load(f):
    d={}
    for l in open(f):
        m=re.match(r'(.*?) \| (\S+) (.*)',l)
        if m: d[(m[1],m[2])]=m[3]
        elif 'SKIP' in l or 'DOCPANIC' in l: d[(l.split(' | ')[0],'-')]=l.strip()[-8:]
    return d
def s(v):
    if v.startswith('ERR'):
        g=re.search(r'decision: (\w+(\(\w+)?)',v); return 'ERR '+(g[1] if g else re.match(r'\w+',v[4:])[0])
    if v.startswith('BODY'): return 'BODY'+(' VOLBAD' if 'VOLBAD' in v else '')+(' gREF' if 'g REF' in v else '')+(" 3'"+re.search(r'REFUSES \["(\w+)',v.split("3'")[1])[1] if "3' REF" in v else '')+(' HOMES' if 'HOMES' in v else '')+(' '+re.search(r'2(ERR \w+|BAD|ok)|t\?',v)[0])
    return v
m,h=load(sys.argv[1]),load(sys.argv[2]); c=collections.Counter(); ex=collections.defaultdict(list)
print(len(m),len(h),len(set(m)^set(h)))
for k in m:
    if k in h:
        a,b=s(m[k]),s(h[k]); d='' if m[k]==h[k] else ' *differs' ; c[a,b+d]+=1; ex[a,b+d].append(k)
for k,v in c.most_common(): print(v,k, ex[k][:3] if (k[0]!=k[1] or 'BAD' in k[1] or 'gREF' in k[1] or 'HOMES' in k[1]) else '')
