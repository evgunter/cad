"""does a name that stood alone at a touch point stand at the other one after an edit? zn_edit.py <dir> <build>"""
import sys,glob,re,collections
d,w=sys.argv[1:3]; nm=collections.defaultdict(dict); st={}
f=lambda n:re.sub(r'through read [0-9a-f]+','R',re.sub(r'of the profile step [0-9a-f]+ ','',n))
for p in glob.glob(f'{d}/o-{w}-edit-?.txt'):
    for l in open(p):
        q=l.rstrip('\n').split('\t')
        if q[0]=='N' and q[5].startswith('V'): nm[q[1],q[2]][f(q[4])]=(q[3],[tuple(map(float,x[2:-1].split(','))) for x in q[5].split('|')])
        elif q[0] in 'BX': st[q[1],q[2]]=q[0]+q[3][:150]
c=collections.Counter()
for (s,a),t in sorted(nm.items()):
    b,lab=s.rsplit('_',1)
    if lab=='base': continue
    b0=nm.get((b+'_base',a),{})
    for n,(how,at) in b0.items():
        if how!='one' or abs(at[0][1])+abs(at[0][2])>1e-6: continue
        x=at[0][0]
        if n not in t: c[lab,'gone']+=1; continue
        h2,a2=t[n]
        if h2=='tied': c[lab,'now tied']+=1; print('TIED',a,s,n[-0:200],a2)
        elif a2[0][0]*x<0: c[lab,'MOVED']+=1; print('MOVED',a,s,at,a2,n[:260])
        else: c[lab,'stays']+=1
for k,v in sorted(c.items()): print(k,v)
print(collections.Counter(v[:1] for v in st.values()))
