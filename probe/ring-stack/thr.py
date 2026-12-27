from mini import *
def fails(ds,b='main3dff'):
    t='\n'+'\n'.join(f'=={k} x\n'+'\n'.join(b_) for k,b_ in ds.items())+'\n'
    o=subprocess.run(['bin/names/'+b],input=t,capture_output=True,text=True).stdout; open('/tmp/thr.out','w').write(o)
    return {k.split()[0]:any('descends from none' in l for l in ls) for k,ls in d('/tmp/thr.out').items() if k.strip()}
if __name__=='__main__':
    al={}
    for i in range(3): al.update(docs(f'scan{i}.docs'))
    from red import build
    L='w14 w136 w263 w314 w359 w480 w514 w763 w775 w803 w899 w940 w1095 w1369 w1404 w1485 w1711 w1845 w1892 w1971 w2070'.split(); out=open('pinch3.docs','w')
    for q in L:
        ps=[l for l in al[q] if l.startswith('prism')]; slab=ps.pop()
        ch=True
        while ch:
            ch=False; o={str(i):build(ps[:i]+ps[i+1:],slab,'zface 1.0')[:-1] for i in range(len(ps)) if len(ps)>2}
            r=fails(o)
            for i,v in r.items():
                if v: ps.pop(int(i)); ch=True; break
        xs=[tuple(map(float,p.split()[1:3])) for p in ps]
        shared=[x for x in sorted({v for t in xs for v in t}) if sum(x in t for t in xs)>=2]
        print(q,len(ps),xs,shared)
        for x in shared: out.write(f'=={q}@{x} x\nat {x}\n'+'\n'.join(build(ps,slab,'zface 1.0')[:-1])+'\n')
