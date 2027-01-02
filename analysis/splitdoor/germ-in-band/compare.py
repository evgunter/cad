import sys,re,collections
def load(f):
    d={}
    for l in open(f):
        m=re.match(r'BAT (.*?): (.*)',l)
        if m: d[m[1]]=m[2]
    return d
def k(v):
    if v.startswith('right'): return 'right'
    if v.startswith('WRONG'): return 'WRONG'
    if 'Classif' in v: return 'FAULT '+re.search('what: "([^"]*)',v)[1][:60]
    return re.sub(r'[,{].*diag.*','',v)[:70] if 'decision' not in v else 'refused '+re.search(r'decision: (.*?), diag',v)[1][:60].split('vertex')[0]
a,b=load(sys.argv[1]),load(sys.argv[2])
print(len(a),len(b),'same key',len(a.keys()&b.keys()))
c=collections.Counter((k(a.get(x,'none')),k(b.get(x,'none'))) for x in a.keys()|b.keys())
for (p,q),n in c.most_common():
    if p!=q: print(n,'|',p,'->',q)
for n,d in(('before',a),('after',b)):
    print(n,collections.Counter(k(v).split()[0] for v in d.values()))
