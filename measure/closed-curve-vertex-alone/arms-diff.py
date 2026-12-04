import re,sys,collections
def load(p):
    d=collections.defaultdict(list)
    for l in open(p):
        if not l.startswith('TMPGATE'): continue
        t=re.search(r'test=(\S+)',l).group(1)
        v=l.split('verdict=')[1].split(' receipt=')[0]
        d[t].append(v)
    return d
def kind(v):
    if v.startswith('Refused(Budget'): return 'Budget'
    if v.startswith('Refused'):
        m=re.search(r'shared: (\w+)',v); return 'R:'+(m.group(1) if m else '?')
    return v.split('(')[0]
b,a=load(sys.argv[1]),load(sys.argv[2])
for lab,d in (('base',b),('arm',a)):
    print(lab, dict(collections.Counter(kind(v) for vs in d.values() for v in vs)))
cb=[(t,v) for t,vs in b.items() for v in vs if v.startswith('Crosses')]
ca=[(t,v) for t,vs in a.items() for v in vs if v.startswith('Crosses')]
print('Crosses byte-identical:', cb==ca, len(cb), len(ca))
mv=collections.Counter()
for t in b:
    for x,y in zip(b[t],a.get(t,[])):
        if kind(x)!=kind(y) or (x.startswith('Crosses')!=y.startswith('Crosses')): mv[(t,kind(x),kind(y))]+=1
for (t,x,y),n in sorted(mv.items()): print(f'  {n} {t}: {x} -> {y}')
