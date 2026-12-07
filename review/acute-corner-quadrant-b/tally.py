import sys, re, collections
def load(p):
    rows=[l.rstrip('\n') for l in open(p)]
    return rows
def verdict(l):
    m=re.search(r'verdict=(.*?) receipt=', l); return m.group(1) if m else '?'
def kind(v):
    if v.startswith('Embedded'): return 'Embedded'
    if v.startswith('Crosses'): return 'Crosses'
    if 'Budget' in v or 'budget' in v: return 'Budget'
    if 'Edge' in v: return 'Refused(Edge)'
    if 'Vertex' in v: return 'Refused(Vertex)'
    return v[:40]
a,b=load(sys.argv[1]),load(sys.argv[2])
for name,r in (('base',a),('arm',b)):
    print(name,len(r),collections.Counter(kind(verdict(l)) for l in r))
ca=[l for l in a if kind(verdict(l))=='Crosses']; cb=[l for l in b if kind(verdict(l))=='Crosses']
print('Crosses identical:', ca==cb, len(ca), len(cb))
# pair asks by test, order within test
def bytest(r):
    d=collections.defaultdict(list)
    for l in r:
        d[re.search(r'test=(\S+)',l).group(1)].append(l)
    return d
da,db=bytest(a),bytest(b)
moves=collections.Counter(); diffs=0
for t in sorted(set(da)|set(db)):
    xa,xb=da.get(t,[]),db.get(t,[])
    if len(xa)!=len(xb): print('COUNT DIFF',t,len(xa),len(xb))
    for p,q in zip(xa,xb):
        if p!=q:
            diffs+=1
            ka,kb=kind(verdict(p)),kind(verdict(q))
            moves[(ka,kb)]+=1
            sa=re.search(r'splits: (\d+)',p).group(1); sb=re.search(r'splits: (\d+)',q).group(1)
            print('DIFF',t,ka,'->',kb,'splits',sa,'->',sb)
print('lines differing',diffs, dict(moves))
