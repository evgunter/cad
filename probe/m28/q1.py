import sys, statistics as st, collections, math
sys.path.insert(0,'/home/user/readcost-scratch'); from an import L
lv,rd=L(sys.argv[1])
print('reads',len(rd))
def q(xs,p): xs=sorted(xs); return xs[min(len(xs)-1,int(p*len(xs)))]
for k in ['ns','miss','reach','depth','params']:
    xs=[r[k] for r in rd]; print(f"{k}: med {q(xs,.5)} p90 {q(xs,.9)} p99 {q(xs,.99)} max {max(xs)} mean {sum(xs)/len(xs):.0f}")
# bins by misses: ns per miss
import itertools
def fit(xs,ys):
    lx=[math.log(x) for x in xs]; ly=[math.log(y) for y in ys]; mx=sum(lx)/len(lx); my=sum(ly)/len(ly)
    b=sum((a-mx)*(c-my) for a,c in zip(lx,ly))/sum((a-mx)**2 for a in lx); return b
for key in ['miss','reach']:
    bins=collections.defaultdict(list)
    for r in rd:
        x=r[key]
        if x<=0: b=0
        else: b=int(math.log2(x))
        bins[b].append(r['ns'])
    print(key,'bins (2^b): n, median ns')
    print('  '+'  '.join(f"{2**b if b else 0}:{len(v)}/{st.median(v):.0f}" for b,v in sorted(bins.items())))
hits=[r for r in rd if r['miss']==0]; print('memo-only reads (0 misses):',len(hits), 'median ns', st.median([r['ns'] for r in hits]) if hits else '-')
ms=[r for r in rd if r['miss']>0]
print('ns/miss median', st.median([r['ns']/r['miss'] for r in ms]), 'slope log ns vs log miss', round(fit([r['miss'] for r in ms],[r['ns'] for r in ms]),3))
print('slope log ns vs log reach (miss>0)', round(fit([r['reach'] for r in ms],[r['ns'] for r in ms]),3))
# per leaf sharing: reach_sum vs memo
rs=sum(l['reach_sum'] for l in lv); un=sum(l['union'] for l in lv); mm=sum(l['misses'] for l in lv)
print(f'per leaf: reach_sum {rs/len(lv):.0f}  union {un/len(lv):.0f}  misses {mm/len(lv):.0f}  reads {sum(l["reads"] for l in lv)/len(lv):.0f} distinct roots {sum(l["distinct_roots"] for l in lv)/len(lv):.0f}')
top=sorted(rd,key=lambda r:-r['ns'])[:10]
for r in top: print(f"  {r['ns']/1e3:.0f}us miss={r['miss']} reach={r['reach']} depth={r['depth']} p={r['params']} {r['kind']} {r['pred']} node={r['node']} {r['ctx']} {r['cls']} {r['ops']}")
