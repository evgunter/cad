import sys,glob,re,os
eps=sys.argv[1]
def rd(p):
    L=open(p).read().strip().split('\n'); l=L[-1]; f=l.split('\t')
    if len(f)<5: return dict(w='',t=0,st=l[:80],vol=[])
    r=f[4]; parts=r.split(' | '); vol=[]
    for q in parts[1:]:
        m=re.match(r'(\S+) (\S+) (\S+) A=(\S+) t=(\S+)',q)
        vol.append((m[1],float(m[2]),float(m[3]),float(m[4]),float(m[5])) if m else (q,))
    sp=re.search(r'spans=\S+',parts[0]); st=re.sub(r' spans=\S+','',parts[0])
    return dict(w=f[2],t=float(f[3]),st=st,sp=sp and sp[0],vol=vol)
n=same=0; ratios=[]
for p in sorted((q for q in glob.glob(f'out/main.{eps}.*') if not q.endswith('tmp')),key=lambda x:(int(x.split(".")[-2]),x)):
    if p.endswith('tmp'): continue
    h=p.replace('out/main.','out/head.')
    if not os.path.exists(h): continue
    a,b=rd(p),rd(h); n+=1; tag='.'.join(p.split('.')[-2:]); iss=[]
    ka=re.sub(r'\d\.\d+(e-?\d+)?','#',a['st']); kb=re.sub(r'\d\.\d+(e-?\d+)?','#',b['st'])
    if ka!=kb: iss.append(f"STATE\n   main {a['st'][:230]}\n   head {b['st'][:230]}")
    for i,(x,y) in enumerate(zip(a['vol'],b['vol'])):
        if len(x)!=len(y) or x[0]!=y[0]: iss.append(f"stop[{i}] {x} -> {y}")
        elif len(x)==5:
            gap=abs(x[1]-y[1]); 
            if gap>x[2]+y[2]+1e-15*abs(x[1])*4: iss.append(f"vol[{i}] gap {gap:.2e} pads {x[2]:.1e} {y[2]:.1e} eps*A {float(eps if eps!='least' else 0)*x[3]:.1e}")
            if y[4]>2*x[4]+.5: iss.append(f"slowread[{i}] {x[4]} -> {y[4]}")
    if a['t']>.3: ratios.append((b['t']/a['t'],tag,a['t'],b['t'],a['w'][:70]))
    if iss: print(tag,a['w'][:110],a.get('sp'),b.get('sp')); [print('  ',i) for i in iss]
    else: same+=1
print(n,'compared',same,'clean; sum main',sum(r[2] for r in ratios),'head',sum(r[3] for r in ratios))
for r in sorted(ratios,reverse=True)[:10]: print('%.2f %s %.1f %.1f %s'%r)
