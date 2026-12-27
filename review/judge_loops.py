"""Judge of whole loops written by `profile/tests/d2.rs`: each pair of segments by `judge.py`.
usage: judge_loops.py FILE [limit]"""
import sys, collections, numpy as np
sys.path.insert(0, __file__.rsplit('/',1)[0])
from judge import *
T=collections.Counter(); shown=collections.Counter(); lim=int(sys.argv[2]) if len(sys.argv)>2 else 10**9
for k,l in enumerate(open(sys.argv[1])):
    if k>=lim: break
    f=l.rstrip('\n').split('|'); eps=h(f[1]); sh=[]
    for s in f[2].split(';'):
        w=s.split(); sh.append((w[0],[h(x) for x in w[1:]]))
    n=len(sh); all_=[]
    for i in range(n):
        for j in range(i+1,n):
            e=[]
            if (i+1)%n==j: e.append('10')
            if (j+1)%n==i: e.append('01')
            v=np.array(sh[i][1][2:4] if e and e[0]=='10' else sh[i][1][0:2])
            r,w=judge(Span(sh[i],v),Span(sh[j],v),e,eps)
            all_+=[(i,j,a,round(float(b),4)) for a,b in r]
    what='+'.join(sorted({x[2] for x in all_})) or 'parts'
    T[(f[0],n,what)]+=1
    if (what!='parts')==(f[0]=='OK'):
        shown[(f[0],what)]+=1
        if shown[(f[0],what)]<=4: print(f[0],what,all_[:4],f[3][:90],'\n   ',f[2])
for a,b in sorted(T.items()): print(b,a)
