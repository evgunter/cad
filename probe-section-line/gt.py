import sys,collections
def rd(f):
    d={}
    for l in open(f,errors='replace'):
        p=l.rstrip().split(' | '); d[p[0]]=(' | '.join(p[1:]))
    return d
base=rd('/home/user/grid-eval-chord.log')
ok=lambda s: s.strip().startswith('ok') or ' ok' in ' '+s[:12]
for g in ['eval','sum','vec','hyp']:
    for s in ['on','chord']:
        try: d=rd(f'/home/user/grid-{g}-{s}.log')
        except OSError: continue
        if len(d)<208: print(g,s,'partial',len(d)); continue
        lost=[k for k in base if ok(base[k]) and not ok(d.get(k,''))]; won=[k for k in base if not ok(base[k]) and ok(d.get(k,''))]
        print(g,s,'ok',sum(map(ok,d.values())),'lost',len(lost),'gained',len(won))
        for k in (lost[:3]+won[:3]): print('    ',k,'|',d[k][:150])
