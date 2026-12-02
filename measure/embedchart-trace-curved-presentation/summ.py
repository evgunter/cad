import re,sys,collections
def kinds(c):
    # compress cx/cy: per vertex list of carrier/img/sh
    out=[]
    for v in re.split(r'\[(?=VertexKey|REFLEX)',c):
        if not v.strip(): continue
        if v.startswith('REFLEX'):
            m=re.search(r'read \S+=(\S+) other \S+=(\S+)',v); out.append('REFLEX(%s,%s)'%m.groups()); continue
        es=re.findall(r'=(\w+)(?:<.*?>)?/(\w+)/(\w)',v)
        out.append('+'.join('%s/%s/%s'%e for e in sorted(es)))
    return ' '.join(sorted(set(out)))
for f in sys.argv[1:]:
    asks=collections.Counter(); ex=collections.Counter(); last=None
    for line in open(f,errors='replace'):
        if 'TMPREFUSE' in line:
            last=line
        if 'TMPGATE' in line:
            m=re.search(r'door=\S+ (\S+) .*verdict=(\w+)',line)
            sc,v=m.groups(); ok=v=='Embedded'; asks[(sc,'E' if ok else 'R')]+=1
            if not ok:
                if last is None: ex['(no refuse line) '+v]+=1
                else:
                    site=re.search(r'site=(\S+) depth=(\d+)',last).groups()
                    m2=re.search(r'exit=(\S+) x=(\w+):\S+ (\S+) .*\| y=(\w+):\S+ (\S+) .*cx=(.*) cy=(.*)$',last)
                    if m2:
                        e,xk,xp,yk,yp,cx,cy=m2.groups()
                        d=int(site[1]); db='d0' if d==0 else ('d%d-%d'%(d//5*5,d//5*5+4))
                        ex['%s/%s %s %s:%s x %s:%s | %s | %s'%(site[0],db,e,xk,xp,yk,yp,kinds(cx),kinds(cy))]+=1
                    else:
                        ex['%s/d%s %s'%(site[0],site[1],last.split('::',2)[-1][:150].strip())]+=1
            last=None
    print('==',f.split('/')[-1], dict(asks))
    for k,n in ex.most_common(): print('  %4d  %s'%(n,k))
