import sys,glob,re,collections
d,w=sys.argv[1:]; T=collections.defaultdict(lambda:collections.defaultdict(dict)); c=collections.Counter()
f=lambda n:re.sub(r'through read [0-9a-f]+','R',re.sub(r'of the profile step [0-9a-f]+ ','',n))
for p in glob.glob(f'{d}/o-{w}-arcs-?.txt'):
    for l in open(p):
        q=l.rstrip('\n').split('\t')
        if q[0] in 'BX': c[q[0]+(re.sub(r'<\d+>|\d+v\d+|[0-9a-f]{12}','#',q[3])[:150] if q[0]=='X' else '')]+=1
        if q[0]=='N' and q[5].startswith('V'):
            at=[tuple(map(float,x[2:-1].split(','))) for x in q[5].split('|')]
            if abs(at[0][1])+abs(at[0][2])<1e-6: a,t=q[1].rsplit('_',1); T[a,q[2]][int(t)][f(q[4])]=[x[0]>0 for x in at]; c['tied' if len(at)>1 else 'one']+=1
for (a,o),s in sorted(T.items()):
    m=[(t,(t+10)%360) for t in s for n,x in s[t].items() if len(x)==1 and len(s.get((t+10)%360,{}).get(n,[]))==1 and s[(t+10)%360][n]!=x]
    far=sum(len({x[0] for x in (v.get(n) for v in s.values()) if x and len(x)==1})>1 for n in {n for v in s.values() for n in v})
    print(a,o,'poses',len(s),'adjacent moves',m[:4],len(m),'names ever at both',far)
print(dict(c))
