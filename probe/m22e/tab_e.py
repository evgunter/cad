import sys,re,collections
def pred(s):
    m=re.search(r'predicate: Some\("([^"]+)',s); return m.group(1) if m else '?'
for f in sys.argv[1:]:
    print('==',f); cur=[]; L=open(f).read().splitlines()
    for i,l in enumerate(L):
        if l.startswith('[p2-leaf]'): cur.append(l); continue
        m=re.match(r'P2E mask (\d+) half ([0-9.]+): receipt Receipt \{ certified: (\d+), refused: (\d+), splits: (\d+) \}; ([0-9.]+) s; by class (.*)',l)
        if not m: continue
        mask,h,c,r,sp,secs,by=m.groups(); h=float(h)
        dts=[float(x.split('\t')[1]) for x in cur]
        bis=collections.Counter(pred(x) for x in cur if '\tBISECT' in x)
        # final leaves = boxes evaluated that were not split; budget leaves: refused lines
        refs=[x for x in L if x.startswith(f'P2E mask {mask} half {m.group(2)}: REFUSED')]
        # predicate of each budget leaf: its own evaluated line (same spans)
        def spans_of_leaf(x): return x.split('\t')[0].split(' ',1)[1]
        evaluated={spans_of_leaf(x):x for x in cur}
        bud=collections.Counter()
        for x in refs:
            sp=re.findall(r'\(([-0-9.e]+), ([-0-9.e]+)\)',x)
            key=None
            for k,v in evaluated.items():
                ax=re.findall(r'=\[([^,]+),([^\]]+)\]',k)
                if len(ax)==len(sp) and all(abs(float(a)-float(c))<1e-12 and abs(float(b)-float(d))<1e-12 for (a,b),(c,d) in zip(ax,sp)): key=k;break
            bud[pred(evaluated[key]) if key else 'not evaluated']+=1
        # certified leaf widths per axis
        cw=collections.defaultdict(list)
        for x in cur:
            if x.endswith('CERTIFIED'):
                for j,(a,b) in enumerate(re.findall(r'=\[([^,]+),([^\]]+)\]',spans_of_leaf(x))): cw[j].append(float(b)-float(a))
        widths=' '.join('ax%d min %.4g'%(j,min(v)/(2*h)) for j,v in sorted(cw.items()))
        mem=[x.split(': ',1)[1] for x in L if x.startswith(f'P2E mask {mask} half {m.group(2)}: members')]
        print(f'{mask} h={h}: leaves {int(c)+int(r)} cert {c} refused {r} {by} | evaluated {len(dts)} leaf-time {sum(dts)/1e3:.1f}s mean {sum(dts)/max(1,len(dts)):.0f}ms | cert-leaf narrowest (frac of root) {widths} | bisect on {dict(bis)} | budget leaves end on {dict(bud)} | {mem}')
        cur=[]
