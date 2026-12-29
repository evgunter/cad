"""odd.py <pr> <main> <set>..: where orders disagree on names in the PR's build: is each odd order's table main's own (kept), or one the PR made?"""
import sys,glob,re,collections
def L(b,s):
    N=collections.defaultdict(dict)
    for f in sorted(glob.glob(f'o-{b}-{s}-?.txt')):
        for l in open(f,errors='replace'):
            p=l.rstrip('\n').split('\t')
            if p[0]=='N': N[p[1],p[2]][p[4]]=(p[3],p[5])
    return N
n=lambda s:re.sub(r'at node <\d+>|of node <\d+>','',re.sub(r'through read [0-9a-f]{12}','r',re.sub(r'step [0-9a-f]{12}','step',s) if 0 else s))
c=collections.Counter()
for s in sys.argv[3:]:
    H,M=L(sys.argv[1],s),L(sys.argv[2],s); g=collections.defaultdict(lambda:collections.defaultdict(list))
    for (sc,a),t in H.items(): g[sc,a[1],tuple(sorted(a[2:]))][tuple(sorted((n(x),n(y[0]),y[1]) for x,y in t.items()))].append(a)
    for (sc,*_),v in g.items():
        if len(v)<2: continue
        ts=sorted(v.items(),key=lambda q:-len(q[1]))
        for t,as_ in ts[1:]:
            for a in as_:
                m=M.get((sc,a)); st='refused on main' if m is None else ('as on main' if m==H[sc,a] else 'MADE BY PR'); c[st]+=1
                d1=[x for x in t if x not in ts[0][0]]; d2=[x for x in ts[0][0] if x not in t]
                if st!='as on main': print(st,s,sc,a,'\n   odd  ',[x[0][:330]+' '+x[2][:60] for x in d1][:2],'\n   most ',[x[0][:330]+' '+x[2][:60] for x in d2][:2])
print(dict(c))
