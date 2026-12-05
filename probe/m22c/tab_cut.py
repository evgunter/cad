import sys,re,collections
# usage: tab_cut.py run.out ...
def pred(s):
    m=re.search(r'predicate: Some\("([^"]+)',s); return m.group(1) if m else ('?' if 'BISECT' in s else '')
for f in sys.argv[1:]:
    L=open(f).read().splitlines()
    leaves=[l for l in L if l.startswith('[p2-leaf]')]
    print('==',f)
    # group leaves by half: leaves precede the receipt line of their half
    cur=[]; out=[]
    for l in L:
        if l.startswith('[p2-leaf]'): cur.append(l)
        m=re.match(r'M19 half ([0-9.]+): receipt Receipt \{ certified: (\d+), refused: (\d+), splits: (\d+) \}.* in ([0-9.]+) s',l)
        if m: out.append((m.groups(),cur)); cur=[]
    for (h,c,r,sp,secs),lv in out:
        h=float(h)
        cert=[l for l in L if l.startswith('M19 half %s: CERTIFIED'%fmt) ] if False else None
        cv=0.0; rv=collections.Counter(); rn=collections.Counter()
        for l in L:
            m=re.match(r'M19 half ([0-9.]+): (CERTIFIED|REFUSED) \[\(([-0-9.e]+), ([-0-9.e]+)\)\](?: key \S+)?(?: \| (.*))?',l)
            if not m or float(m.group(1))!=h: continue
            w=(float(m.group(4))-float(m.group(3)))/(2*h)
            if m.group(2)=='CERTIFIED': cv+=w
            else:
                k=re.split(r'[ ({]',m.group(5))[0]; rv[k]+=w; rn[k]+=1
        mem=[l for l in L if l.startswith('M19 half %s: P2 members'%m.group(1) if False else 'M19 half ') and 'P2 members' in l and float(l.split()[2][:-1])==h]
        dts=[float(x.split('\t')[1]) for x in lv]
        bis=collections.Counter(pred(x) for x in lv if '\tBISECT' in x)
        refl=collections.Counter(x.split('\t')[2][:60] for x in lv if '\tREFUSED' in x)
        print(f'half {h}: cert {c} ({cv:.4f}) refused {dict(rn)} vol {dict((k,round(v,4)) for k,v in rv.items())} splits {sp} drive {secs}s leaves-evaluated {len(dts)} leaf-time sum {sum(dts)/1e3:.1f}s mean {sum(dts)/max(1,len(dts)):.0f}ms | bisect on {dict(bis)} | leaf-refused {dict(refl)}')
        for x in mem: print('   ',x.split(': ',1)[1])
