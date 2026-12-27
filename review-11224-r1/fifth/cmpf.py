import glob,re,collections
R={}; S=collections.defaultdict(list)
for p in glob.glob('f/*.txt'):
    k,e1,rest=re.match(r'f/(\d)-(1e-\d+)-(.*)\.txt',p).groups(); a,m,amp=rest.split('-'); cur=[]
    for l in open(p):
        if l.startswith('R1F'):
            w=l.split(); s=int(w[3]); 
            off=float(w[w.index('off')+1]) if ' ok ' in l else None
            sp=int(w[w.index('spans')-1]) if off is not None else 0
            t=float(w[-1]) if off is not None else 0
            R[(k,e1,amp,s,m)]=(off,sp,t,l.strip()[:230],cur); cur=[]
        elif 'R1S' in l:
            g=re.search(r'samples (\d+) -> (\d+) in ([\d.]+)s worst ([\d.]+|NaN) eps, its middle ([\d.]+|NaN).*unsettled (\d+)',l); cur.append(tuple(float(x) for x in g.groups()))
T=collections.defaultdict(lambda:collections.Counter()); W=collections.defaultdict(list)
for (k,e,amp,s,m),v in R.items():
    if m!='none': continue
    o=R.get((k,e,amp,s,'samp_off'))
    if o is None: continue
    c=T[(k,e,amp)]; c['n']+=1; c['ok/ok' if v[0] is not None and o[0] is not None else 'LOST' if o[0] is not None else 'won' if v[0] is not None else 'both refuse']+=1
    if (v[0] is None)!=(o[0] is None): print('DIFF',v[3],'||',o[3])
    if v[0] is not None and o[0] is not None:
        W[(k,e,amp)].append((v[0],o[0],v[1],o[1],v[2],o[2],max([x[3] for x in v[4]] or [0]),max([x[3] for x in o[4]] or [0]),sum(x[2] for x in v[4])))
for q in sorted(T):
    w=W[q]; print(q,dict(T[q]))
    if w: print('   carrier off eps: with %.3f without %.3f | >1eps with %d without %d | spans %d vs %d | time %.2f vs %.2f, pass %.3f | worst gap %.3f vs %.3f'%(max(x[0] for x in w),max(x[1] for x in w),sum(x[0]>1 for x in w),sum(x[1]>1 for x in w),sum(x[2] for x in w),sum(x[3] for x in w),sum(x[4] for x in w),sum(x[5] for x in w),sum(x[8] for x in w),max(x[6] for x in w),max(x[7] for x in w)))
