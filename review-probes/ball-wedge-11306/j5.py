import sys,re,collections
"""judge: volumes against the clear seam and inclusion-exclusion, and the trace of tied holes"""
R=collections.defaultdict(dict); tr=collections.defaultdict(list); at=None
for f in sys.argv[1:]:
    for l in open(f):
        l=l.rstrip()
        if l.startswith('B '): sc=l[2:]; at=None
        elif l.startswith('O '): at=tuple(l.split()[1:3])
        elif l.startswith('R '):
            _,n,i,rest=l.split(' ',3) if len(l.split(' ',3))==4 else (l.split(' ')+[''])[:4]
            R[n][i]=rest
        elif l.startswith(('TIE','CAPT')): tr[at].append(l)
G=collections.defaultdict(dict)
for n in R: a,t=n.rsplit('@',1); G[a][float(t)]=R[n]
V=lambda r:float(re.search(r'vol=(\S+)',r)[1]) if 'vol=' in r else 0. if r=='empty' else None
c=collections.Counter(); T=collections.Counter(); TS=collections.Counter()
for a,by in G.items():
    ref=by.get(23.0,{})
    for t,r in by.items():
        A,B=(V(r[k]) if k in r else None for k in 'AT')
        for i,x in r.items():
            if i in 'AT' or i=='?' or not re.match(r'(Sub|Inter|Union)_',i):
                if 'PANIC' in x: c['PANIC']+=1; print('PANIC',a,t,x[:200])
                continue
            v=V(x); k=tuple(tr.get((f'{a}@{t:g}' if (f'{a}@{t:g}',i) in tr else f'{a}@{t}',i),[]))
            for q in k: T[q]+=1
            tied=any('NEW' in q for q in k)
            if v is None:
                c['refused'+(' tied' if tied else '')]+=1
                w=ref.get(i)
                if t!=23 and w and V(w) is not None: c['refused, clear builds'+(' tied' if tied else '')]+=1; TS[re.sub(r'[0-9a-f]*v?\d[\d.e-]*','#',x)[8:190]+(' | '+','.join(sorted(set(k))) if tied else '')]+=1
                continue
            c['built'+(' tied' if tied else '')]+=1
            und='CensusUndecidable' in x
            if und: c['census undecided']+=1
            if x!='empty' and ('geom=ok' not in x or ('pseudo=ok' not in x and not und)): c['INVALID']+=1; print('INVALID',a,t,i,x[:300],'| clear:',(ref.get(i) or '')[:200])
            if v!=v: c['vol nan']+=1; continue
            w=ref.get(i)
            if t!=23 and w and V(w) is not None:
                if abs(V(w)-v)>1e-6: c['VOL vs clear']+=1; print('VOL',a,t,i,v,'clear',V(w),k)
                else: c['vol same']+=1
            it=r.get('Inter_at'); X=V(it) if it else None
            if X is not None and A is not None and B is not None:
                e={'Sub_at':A-X,'Sub_ta':B-X,'Union_at':A+B-X,'Union_ta':A+B-X,'Inter_ta':X}.get(i)
                if e is not None:
                    if abs(e-v)>1e-6: c['VOL incl-excl']+=1; print('IE',a,t,i,v,e,k)
                    else: c['incl-excl ok']+=1
print(dict(c)); print(dict(T))
for k,v in TS.most_common(12): print(v,k)
