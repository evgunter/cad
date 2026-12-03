import os, re, sys, collections
O='/home/user/fold-measure/measure/embedchart-fold-back-fix/sphere'
def read(p):
    if not os.path.exists(p): return None
    t=open(p,errors='replace').read()
    v=[]
    for l in t.splitlines():
        if l.startswith('TMPGATE'):
            m=re.search(r'door=(\S+) (\S+) solid=\S+ faces=(\d+) verdict=([A-Za-z]+)',l)
            if m: v.append(m.groups())
    rc=re.findall(r'rc=(\d+)',t)
    ok='test result: ok' in t
    rpe=t.count('TMPRPE'); guard=t.count('TMPGUARD')+t.count('TMPHULL')
    return v, (rc[-1] if rc else '?'), ok, rpe, guard
moved=[]; cnt=collections.Counter(); crosses={'before':0,'after':0}; rpe_tests=0; guard_tests=0
for f in sorted(os.listdir(O+'/after')):
    a=read(O+'/after/'+f); b=read(O+'/before/'+f)
    if a is None or b is None: continue
    cnt['compared']+=1
    va,rca,oka,rpe,guard=a; vb,rcb,okb,_,_=b
    if rpe: rpe_tests+=1
    if guard: guard_tests+=1
    crosses['before']+=sum(1 for x in vb if x[3]=='Crosses'); crosses['after']+=sum(1 for x in va if x[3]=='Crosses')
    if rca=='124' or rcb=='124': cnt['capped']+=1
    if (oka,rca)!=(okb,rcb): cnt['outcome-differs']+=1
    ca=collections.Counter(va); cb=collections.Counter(vb)
    if ca!=cb:
        n=min(len(va),len(vb))
        pairs=[(vb[i][3],va[i][3]) for i in range(n) if vb[i]!=va[i]]
        moved.append((f[:-4], rcb, rca, len(vb), len(va), collections.Counter(pairs)))
print(dict(cnt), 'crosses', crosses, 'tests reading stops corners', rpe_tests, 'guard/hull firing', guard_tests)
for m in moved: print('MOVED', m)
