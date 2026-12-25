import sys; sys.argv=[sys.argv[0],'-']+sys.argv[1:]
src=open('/tmp/w/h/cmpslit.py').read().split("b,h=")[0]; exec(src)
b,h=rd(sys.argv[2]),rd(sys.argv[3]); only=sys.argv[4:]
for s in h:
    if only and s not in only: continue
    gb,gh=C.defaultdict(list),C.defaultdict(list)
    for o,t in b[s].items(): gb[tuple(t)].append(o)
    for o,t in h[s].items(): gh[tuple(t)].append(o)
    if gb==gh and not only: continue
    print('==',s,'main tables',len(gb),'head tables',len(gh))
    ref=set(next(iter(gh)))
    for nm,g in(('main',gb),('head',gh)):
        for t,os in g.items():
            print(' ',nm,len(os),os[:3])
            if t[0].startswith(('REF','PAN')): print('     ',t[0][:330]); continue
            if set(t)!=ref or nm=='head':
              for x in sorted(set(t)): 
                if (x not in ref) or (nm=='head' and set(t)==ref and any(x not in q for q in gb)) or only: print('     ',x)
