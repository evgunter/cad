import sys,collections,re; D='/tmp/selection-form-A/'; sys.path.insert(0,D)
import ref
from flint import arb
T=collections.defaultdict(collections.Counter); W=collections.defaultdict(collections.Counter); ex=[]
for k in range(3):
    L=open(D+f'door_{k}.txt').read().split('\n')
    for i,l in enumerate(L):
        if not l.startswith('POSE'): continue
        eps,fam,kind,v,P=ref.parse(l)
        try: s=float(ref.shift(P,kind))/eps; r=ref.one(l) if False else None
        except Exception as e: continue
        gap=min(float(abs(c[2]-lv)) for c in ref.crits(P,kind) for lv in ref.levels(P))/eps
        b='s 10-30' if s<30 else 's 30-100' if s<100 else 's 100-1e3' if s<1e3 else 's >1e3'
        n='fold' if gap>3*s else 'plain'
        T[(b,n)][v[3]]+=1
        if v[3]=='R':
            m=re.search(r'WHY (\w+)',L[i+1]); q=re.search(r'predicate: Some\("(\w+)"',L[i+1]); W[(b,n)][m[1]+(' '+q[1] if q else '')]+=1
for k in sorted(T): print(k,dict(T[k]),W[k].most_common(4))
