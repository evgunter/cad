import re,collections,sys
def load(p):
    d=collections.defaultdict(collections.Counter)
    for l in open(p):
        if not l.startswith('TMPGATE'): continue
        t=re.search(r'test=(\S+)',l).group(1)
        v=re.search(r'verdict=(.*) receipt=',l).group(1)
        v=re.sub(r'FaceKey\(\w+\)','F',v); v=re.sub(r'EdgeKey\(\w+\)','E',v); v=re.sub(r'VertexKey\(\w+\)','V',v)
        v=re.sub(r'a: F, b: F, ','',v)
        d[t][v]+=1
    return d
b,a=load('census-before.txt'),load('census-after.txt')
tot=lambda d: sum((c for t in d.values() for c in [t]),collections.Counter())
def kind(c): 
    k=collections.Counter()
    for v,n in c.items(): k[v.split('(')[0]]+=n
    return k
print('before',kind(tot(b)),'after',kind(tot(a)))
for t in sorted(set(b)|set(a)):
    if b[t]!=a[t]:
        print('==',t); print('  before',dict(b[t])); print('  after ',dict(a[t]))
