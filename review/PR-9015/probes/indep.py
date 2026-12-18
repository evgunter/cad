import sys,collections
src=open('oracle.py').read().replace('\nmain()\n','\n'); ns={}; exec(src,ns); judge=ns['judge']; K=10
def cls(fam,v):
    if fam=='ray': return v.split(':')[0]
    if v.startswith('refused'): return 'refused'
    return v[:5]+('T' if 'Touch' in v else '')
rows=[l.rstrip('\n').split('\t') for l in open(sys.argv[1])]
rows=[r for r in rows if r[0] in('ray','door')]
# generation order: for each geometry, big loops outside k; index rows by (fam,kind,place,r,beta,k,rname) occurrence number
occ=collections.Counter(); groups=collections.defaultdict(dict)
for r in rows:
    base=(r[0],r[1],r[3],r[4],r[5],r[7],r[13]); key=base+(r[6],)
    i=occ[key]; occ[key]+=1
    groups[base+(i,)][r[6]]=r
tot=collections.Counter()
for g,byD in groups.items():
    js={D:judge(r) for D,r in byD.items()}
    eps=js['0']['eps']; out=all(abs(j['depth'])>K*eps for j in js.values())
    cs={D:cls(r[0],r[16]) for D,r in byD.items()}
    same=len(set(cs.values()))==1
    tot[(g[0],'out' if out else 'in','same' if same else 'DIFFER')]+=1
    if out and not same and tot['shown']<8: tot['shown']+=1; print(g,cs)
print(dict(tot))
