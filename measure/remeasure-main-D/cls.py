import sys,re,collections,glob,os
# usage: cls.py outdir  -> per test summary
def corner_shapes(c):
    # c like 'Cylinder[true, false][VertexKey(5v3)*: EdgeKey(..)=Ellipse/harm/S ... oc=.. cos=..][...]'
    if not c: return []
    m=re.match(r'(\w+)\[(\w+), (\w+)\]',c)
    if not m: return []
    surf=m.group(1); per=(m.group(2)=='true' or m.group(3)=='true')
    out=[]
    for g in re.findall(r'\[VertexKey\([^)]*\)(\*?):([^\]]*)\]',c):
        star,body=g
        walls=re.findall(r'EdgeKey\([^)]*\)=(\w+)/(\w+)/([SO])'.replace('O','o'),body)
        nS=sum(1 for w in walls if w[2]=='S')
        cos=re.search(r'cos=(\S+)',body); cos=float(cos.group(1)) if cos else float('nan')
        oc=re.search(r'oc=(\w+)',body); oc=oc.group(1) if oc else '-'
        kinds='+'.join(f'{a}/{b}' for a,b,_ in walls)
        if len(walls)>=3: sh=f'{len(walls)}walls'
        elif nS==2: sh='both-shared'
        elif nS==1: sh='one-shared'
        else: sh='vertex-alone'
        ang = (round(__import__('math').degrees(__import__('math').acos(max(-1,min(1,cos)))) ) if cos==cos else 'nan')
        out.append(f'{surf}:{sh}:{kinds}:oc={oc}:ang={ang}')
    return out
def parse(f):
    asks=[]; last=None
    for line in open(f,errors='replace'):
        for tok in ('TMPREFUSE','TMPGATE'):
            if tok in line and not line.startswith(tok): line=line[line.index(tok):]
        if line.startswith('TMPREFUSE'):
            last=line.strip()
        elif line.startswith('TMPGATE'):
            m=re.search(r'door=(\w+) (\w+) solid=SolidKey\((\w+)\).*?verdict=(\w+)',line)
            door,sc,solid,verd=m.groups()
            v=re.search(r'verdict=(.*?) receipt=',line).group(1)
            rec=None
            if verd!='Embedded' and last:
                rec=last
            asks.append((sc,door,solid,verd,v,rec)); last=None
    return asks
def exit_of(rec):
    if rec is None: return ('?','',[])
    site=re.search(r'site=(\w+) depth=(\d+)',rec)
    note=rec.split(' :: ',1)[1] if ' :: ' in rec else ''
    ex=re.search(r'exit=(\S+)',note)
    ex=ex.group(1) if ex else ''
    r=re.search(r' r=(\w+)',rec); r=r.group(1) if r else ''
    stop=re.search(r'stop=(\w+\(\w+\)|\w+)',rec); 
    kind=f'{site.group(1)}:{r or (stop.group(1) if stop else "")}:{ex}@d{site.group(2)}'
    xs=re.search(r'x=(\w+):FaceKey\((\w+)\) (\S+)',note); ys=re.search(r'y=(\w+):FaceKey\((\w+)\) (\S+)',note)
    pres=f'{xs.group(1)}:{xs.group(3)[:22]} x {ys.group(1)}:{ys.group(3)[:22]}' if xs and ys else ''
    cx=re.search(r' cx=(.*?) cy=',note); cy=re.search(r' cy=(.*)$',note)
    shapes=corner_shapes(cx.group(1) if cx else '')+corner_shapes(cy.group(1) if cy else '')
    return (kind,pres,shapes)
d=sys.argv[1]
for f in sorted(glob.glob(d+'/*.log')):
    t=os.path.basename(f)[:-4]
    asks=parse(f)
    tail=open(f,errors='replace').read()
    res='PASS' if re.search(r'test result: ok',tail) else ('FAIL' if 'test result: FAILED' in tail else 'NORESULT')
    cnt=collections.Counter((a[0],a[3]) for a in asks)
    print(f'== {t} [{res}] asks: '+', '.join(f'{k[0]} {k[1]} {v}' for k,v in sorted(cnt.items())))
    ex=collections.Counter(); shp=collections.Counter()
    for a in asks:
        if a[3]=='Embedded': continue
        k,p,s=exit_of(a[5])
        ex[(a[0],a[4][:90],k,p)]+=1
        for x in s: shp[x]+=1
    for k,v in ex.most_common(): print(f'   {v:4d} {k[0]} {k[2]} | {k[3]} | {k[1]}')
    for k,v in shp.most_common(): print(f'      shape {v:4d} {k}')
