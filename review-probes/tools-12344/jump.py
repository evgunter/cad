"""jump.py <build> [set]: after one part moves by d, does a name that is alone stand at the nearest place, or has it jumped? For the cut by an assembly (=S<order>), by the union (=Svv) and by the list (=Slist)"""
import sys,glob,re,collections,math
b=sys.argv[1]; s=sys.argv[2] if len(sys.argv)>2 else 'edit'
n=lambda s:re.sub(r'through read [0-9a-f]{12}','r',s)
V=collections.defaultdict(dict); ok=set()
for f in glob.glob(f'o-{b}-{s}-?.txt'):
    for l in open(f):
        p=l.rstrip('\n').split('\t')
        if p[0]=='B': ok.add((p[1],p[2]))
        if p[0]=='N' and p[5][0]=='V': V[p[1],p[2]].setdefault(n(p[4]),[]).append((p[3],[tuple(map(float,x[2:-1].split(','))) for x in p[5].split('|')]))
c=collections.Counter(); ex=collections.defaultdict(list)
for (sc,a),t in V.items():
    base,d=sc.rsplit('~',1)
    if d=='base': continue
    t0=V.get((base+'~base',a)); k='assembly' if a not in('=Svv','=Slist') else a
    if not t0: continue
    d=abs(float(d)); all1=[q for es in t.values() for _,ps in es for q in ps]
    for nm,es in t0.items():
        if len(es)>1 or es[0][0]!='one': c[k,'tied or doubled']+=1; continue
        at=es[0][1][0]
        if nm not in t: c[k,'gone']+=1; continue
        es2=t[nm]
        if len(es2)>1 or es2[0][0]!='one': c[k,'now tied']+=1; continue
        to=es2[0][1][0]; m=math.dist(at,to); near=min(math.dist(at,q) for q in all1)
        if m<=6*d+1e-9: c[k,'stays']+=1
        else: c[k,'JUMPS']+=1; ex[k].append((sc,a,at,to,round(near,3),nm[:330]))
for x in sorted(c.items()): print(x)
for k in ex: 
    for e in ex[k][:6]: print(k,e)
