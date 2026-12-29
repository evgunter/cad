import sys,re,collections
def rd(f):
    d={}
    for l in open(f):
        m=re.match(r'(\S+) (t=\S+: )?(.*)',l)
        if m and (m[3].startswith(('vol','REFUSED','SKIP','PANIC')) or 'panick' in m[3]): d[m[1]]=m[3]
    return d
for f in sys.argv[1:]:
    a,b=rd(f+'.main'),rd(f+'.out'); c=collections.Counter(); odd=[]
    for n in a.keys()&b.keys():
        x,y=a[n],b[n]; ox,oy=x.startswith('vol'),y.startswith('vol')
        if ox and oy:
            k=lambda s:(s.split()[0],s.split()[1]); same=k(x)==k(y); c['both open, same' if same else 'both open, DIFFER']+=1
            if not same: odd.append((n,k(x),k(y)))
        elif ox: c['main only']+=1; odd.append((n,y[:200]))
        elif oy: c['head only']+=1; c['  main said '+re.sub(r'.*\| ','',x)[:110]]+=1
        else:
            s=re.sub(r'\d+v\d+','',x)[:300]==re.sub(r'\d+v\d+','',y)[:300]; c['both refuse, same' if s else 'both refuse, other words']+=1
            if not s: c['  %s -> %s'%(re.sub(r'.*\| ','',x)[:70],re.sub(r'.*\| ','',y)[:70])]+=1
    print('==',f,len(a),len(b)); [print('  ',v,k) for k,v in sorted(c.items(),key=lambda q:q[0].startswith(' '))]; print(*odd[:6],sep='\n')
