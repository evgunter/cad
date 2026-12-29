import json,collections,re,sys
P=sys.argv[1]; H,B=(json.load(open(f'{P}/{x}_bw.json')) for x in 'nm'); C=collections.Counter(); W=collections.Counter(); bad=[]
near=lambda a,b:len(a)==len(b) and all(x==y or (x!='tie' and y!='tie' and len(x)==len(y) and all(abs(s-t)<.035 for s,t in zip(x,y))) for x,y in zip(a,b))
same=lambda a,b:set(a)==set(b) and all(near(a[k],b[k]) for k in a)
fam=lambda k:re.match(r'[a-z]+(_[a-z])?',k.split()[1])[0]
for k,h in H.items():
    if 'ERR' in h: print('SCENE',k,h['ERR'][:200]); continue
    b=B.get(k,{})
    for op,x in h.items():
        y=b.get(op) if 'ERR' not in b else None; f=fam(k); s=lambda z:'?' if z is None else 'refuses' if 'ERR' in z else 'builds'; C[f,s(y)+' -> '+s(x)]+=1
        if 'ERR' in x: W[f,('BUG ' if 'defect' in x['ERR'] or 'kernel bug' in x['ERR'] else '')+re.sub(r'[0-9a-f]{12}|\d+v\d+|-?\d[\d.e-]*','#',x['ERR'])[-200:]]+=1
        else:
            dv=x['v']-x['want'] if x['want'] is not None else 0
            if abs(dv)>4e-5*max(1,abs(x['want'] or 1)): bad.append((k,op,'VOLUME',x['v'],x['want'],'on main '+(str(y.get('v')) if y else '?')))
            if abs(x['mv']-x['v'])>.02*max(1,x['v'])**.5+.02: bad.append((k,op,'MESH',x['mv'],x['v']))
            if x['ok'] is not True: bad.append((k,op,'INVALID',x['ok'],'main',y and y.get('ok')))
            if not x['wt']: bad.append((k,op,'LEAKS','main',y and y.get('wt')))
            if y and 'ERR' not in y:
                if not same(x['n'],y['n']): bad.append((k,op,'NAMES'))
                if sum(x['ties'])>sum(y['ties']): bad.append((k,op,'TIES',x['ties'],y['ties']))
                if x['fev']!=y['fev']: bad.append((k,op,'FEV',x['fev'],y['fev']))
        if y and 'ERR' not in y and 'ERR' in x: bad.append((k,op,'LOST',x['ERR'][-150:]))
    for p,q in ('IJ','UV','NM'):
        if p in h and q in h:
            x,y=h[p],h[q]
            if ('ERR' in x)!=('ERR' in y): bad.append((k,p+q,'ONE ORDER ONLY','main',[('ERR' in b.get(z,{})) for z in (p,q)]))
            elif 'ERR' not in x and not same(x['n'],y['n']): C['zz order names differ '+p+q,fam(k)]+=1
for a,n in sorted(C.items()): print(n,*a)
for a,n in W.most_common(25): print('  ',n,*a)
K=collections.Counter((fam(x[0]),x[2]) for x in bad); print(K)
for x in bad[:int(sys.argv[2]) if len(sys.argv)>2 else 25]: print(x)
