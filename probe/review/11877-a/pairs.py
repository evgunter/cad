# Each refusal or answer against the crossings that its pairs kept: per op, the
# counts at the pairs of a pinched vertex.
import sys,collections,re
c=collections.Counter(); ex={}
for f in sys.argv[1:]:
    res={}; prs=collections.defaultdict(list)
    for l in open(f):
        if l.startswith('LOG'):
            p=l.split()
            if p[4]=='PAIR': prs[(p[1],p[2],p[3])].append((p[7],p[8],p[9]))
        elif ' | ' in l:
            k,*v=l.strip().split(' | ')
            if len(v)>1:
                for x in v:
                    if x[0]!='#':
                        n,g=x.split('=',1); res[(*k.split(),n)]=g
    for k,g in res.items():
        ps=prs.get(k,[])
        ns=sorted(int(p[0][2:]) for p in ps); bt=any(not p[1].endswith('/0') for p in ps)
        t=(g.split(' ')[0][:40], tuple(ns), 'inside' if bt else '')
        c[t]+=1; ex.setdefault(t,k)
for t,n in sorted(c.items(), key=lambda x:(x[0][0],-x[1])): 
    print(n,*t,'e.g.',*ex[t])
