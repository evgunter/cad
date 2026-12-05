import sys,re,collections
NAMES=['r','depth','x']
def parse(f,mask,half):
    # leaves for one drive
    L=open(f).read().splitlines(); out=[]; cur=[]
    for l in L:
        if l.startswith('[p2-leaf]'): cur.append(l); continue
        m=re.match(r'P2E mask (\d+) half ([0-9.]+): receipt',l)
        if m:
            if m.group(1)==mask and float(m.group(2))==half: return cur
            cur=[]
    return None
def box(l): return tuple((float(a),float(b)) for a,b in re.findall(r'=\[([^,]+),([^\]]+)\]',l.split('\t')[0]))
def pred(l):
    m=re.search(r'predicate: Some\("([^"]+)',l); return m.group(1) if m else None
def marg(l):
    m=re.search(r'Enclosure \{ lo: ([-0-9.e]+), hi: ([-0-9.e]+)',l); return (float(m.group(1)),float(m.group(2))) if m else ('Invalid' if 'MarginDiag(Invalid)' in l else None)
def node(l):
    m=re.search(r'deciding=(\d+)',l); return m.group(1) if m else None
f,mask,half=sys.argv[1],sys.argv[2],float(sys.argv[3])
lv=parse(f,mask,half)
B={box(l):l for l in lv}
axes=[NAMES[i] for i in range(3) if mask[i]=='1']
tally=collections.Counter(); narrow=collections.defaultdict(list); examples=[]
for b,l in B.items():
    if '\tBISECT' not in l: continue
    # find children: boxes equal except one axis halved
    cut=None;kids=[]
    for j in range(len(b)):
        lo,hi=b[j]; mid=0.5*(lo+hi)
        k1=b[:j]+((lo,mid),)+b[j+1:]; k2=b[:j]+((mid,hi),)+b[j+1:]
        if k1 in B and k2 in B: cut=j;kids=[B[k1],B[k2]]
    p=pred(l); tally[(node(l),p,axes[cut] if cut is not None else 'none(budget)')]+=1
    pm=marg(l)
    if isinstance(pm,tuple) and kids:
        w=pm[1]-pm[0]; cw=[]
        for k in kids:
            km=marg(k)
            cw.append((km[1]-km[0]) if isinstance(km,tuple) and pred(k)==p else (0.0 if '\tCERTIFIED' in k else None))
        narrow[(p,axes[cut])].append((w,cw))
        if len(examples)<5 or (axes[cut]=='depth' and sum(1 for e in examples if e[1]=='depth')<2):
            examples.append((p,axes[cut],b,pm,[(marg(k) if pred(k)==p else k.split('\t')[2][:20]) for k in kids]))
print(f'{f} mask {mask} half {half}: bisects by (node, predicate, axis cut):')
for k,v in sorted(tally.items(),key=lambda x:-x[1]): print('   ',v,k)
for (p,a),xs in narrow.items():
    rat=[max(c for c in cw if c is not None)/w for w,cw in xs if any(c is not None for c in cw) and w>0]
    if rat: print(f'    margin narrowing {p} on {a}: n={len(rat)} widest-child/parent median {sorted(rat)[len(rat)//2]:.3f} min {min(rat):.3f} max {max(rat):.3f}')
for e in examples[:7]: print('    eg',e[0],'cut',e[1],'box',[tuple(round(x,4) for x in iv) for iv in e[2]],'parent',e[3],'children',e[4])
# junction: after a cut on each axis, how many children still block on the same predicate
res=collections.defaultdict(collections.Counter)
for b,l in B.items():
    if '\tBISECT' not in l: continue
    p=pred(l)
    for j in range(len(b)):
        lo,hi=b[j]; mid=0.5*(lo+hi)
        k1=b[:j]+((lo,mid),)+b[j+1:]; k2=b[:j]+((mid,hi),)+b[j+1:]
        if k1 in B and k2 in B:
            for k in (B[k1],B[k2]):
                res[(p,axes[j])]['certified' if '\tCERTIFIED' in k else ('same predicate' if pred(k)==p else 'other: '+str(pred(k)))]+=1
for k,v in sorted(res.items()): print('    children after a cut',k,dict(v))
