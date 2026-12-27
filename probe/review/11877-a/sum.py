import sys,re,collections
f=sys.argv[1]
rows={}
for l in open(f):
    k,*v=l.strip().split(' | ')
    rows[k]=v
b=[k for k,v in rows.items() if v!=['unbuilt']]
print(f,len(rows),'built',len(b))
c=collections.Counter()
for k in b:
    for w in [x for x in rows[k] if x[0]!='#']:
        n,g=w.split('=',1); c[g.split(' ')[0]+('' if 1 else '')]+=1
for g,n in c.most_common(16): print('   ',n,g)
for k in b:
    for w in [x for x in rows[k] if x[0]!='#']:
        if 'WRONG' in w or 'PANIC' in w or 'names' in w: print('  !!',k,w)
