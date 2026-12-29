import sys,re,json,collections
refs=json.load(open(sys.argv[2])) if len(sys.argv)>2 else {}
c=collections.Counter(); ref=collections.Counter(); bad=[]
for l in open(sys.argv[1]):
    m=re.match(r'(\S+?)( t=(\S+))?: (.*)',l)
    if not m: continue
    n,t,x=m[1],m[3],m[4]
    if x.startswith('SKIP'): c['skip '+x[5:30]]+=1; continue
    if x.startswith('PANIC'): bad.append(l); c['PANIC']+=1; continue
    if x.startswith('REFUSED'):
        k=re.match(r'REFUSED (\w+)',x)[1]; c['refused']+=1; s=x.split('|',1)[1][:170]; ref[k+' '+re.sub(r'[\d.e-]+ m\b','# m',s)]+=1; continue
    c['open']+=1; why=[]
    if 'tier3' not in x: why.append('tier3')
    if 'NOMESH' in x: why.append('nomesh')
    if 'check=false' in x: why.append('check')
    for k in ('sheets','rimpts: bad','points: bad','odd'):
        v=re.search(k+r'=(\d+)',x)
        if v and int(v[1]): why.append(f'{k}={v[1]}')
    if ' STEP ' in x: why.append('step')
    v=re.search(r'dvol=(\S+)',x)
    if v and abs(float(v[1]))>1e-6: why.append('stepvol')
    if n in refs and 'vol' in refs[n]:
        got=float(re.search(r'vol=(\S+)',x)[1]); w=refs[n]['vol']; c['volref']+=1
        if abs(got-w)>5e-6*abs(w)+1e-3: why.append(f'VOL {got} want {w:.4f}')
        if refs[n].get('holesapart',9)<=0: c['open with holes overlapping in hollow']+=1
    if why: bad.append(n+' '+str(why)+' | '+x[:420])
print(dict(c))
for k,v in ref.most_common(): print(v,k)
print(len(bad),'BAD'); print('\n'.join(bad[:int(sys.argv[3]) if len(sys.argv)>3 else 12]))
