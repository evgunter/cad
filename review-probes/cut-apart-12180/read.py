"""read.py <build> <set>...: per result group (scene): shapes, volumes, mesh, names over orders; refusals"""
import sys,glob,re,collections
b=sys.argv[1]
def n(s): 
    s=re.sub(r'through read [0-9a-f]{12}','r',s); return re.sub(r'at node <\d+>|of node <\d+>','',s) if NODE else s
NODE='-n' not in sys.argv
tot=collections.Counter(); refs=collections.defaultdict(list)
for st in [a for a in sys.argv[2:] if a[0]!='-']:
    B={};C={};N=collections.defaultdict(dict);X={};P={};sc=collections.OrderedDict();Yl=[]
    for f in sorted(glob.glob(f'o-{b}-{st}-?.txt')):
        for l in open(f,errors='replace'):
            p=l.rstrip('\n').split('\t'); k=(p[1],p[2]) if len(p)>2 else p[1]
            if p[0]=='BEGIN': sc[p[1]]=[]
            elif p[0]=='B': B[k]=p[3]; sc[p[1]].append(p[2])
            elif p[0]=='C': C[k]=p[3]
            elif p[0]=='X': X[k]=p[3]; sc[p[1]].append(p[2])
            elif p[0]=='P': P[p[1]]=p[2]
            elif p[0]=='N': N[k][p[4]]=(p[3],p[5])
            elif p[0]=='Y': Yl.append(p)
    for k,c in C.items():
        v=re.search(r'vol=(\S+)',B[k]).group(1); m=re.search(r'meshvol=(\S+)',c)
        tot['bodies']+=1
        if 'PANIC' in c or 'NOMESH' in c: tot['NO MESH']+=1; print('MESH',st,k,c[:230])
        elif 'apart=0' not in c: tot['FACE APART']+=1; print('APART',st,k,c)
        elif 'check=ok' not in c: tot['CHECK '+re.search(r'check=(\w+)',c).group(1)]+=1
        if v=='NaN' or (m and abs(float(v)-float(m.group(1)))>.05): print('VOL',st,k,v,c)
        if 'geo=true' not in B[k]: print('GEO',st,k,B[k])
        t=sum(1 for h,_ in N[k].values() if h=='tied'); tot['with ties']+=t>0; tot['ties']+=t; tot['names']+=len(N[k])
    for s,ks in sc.items():
        g=collections.defaultdict(list)
        for a in ks: g[(a[1],tuple(sorted(a[2:])))].append(a)   # same op, same members
        for gk,as_ in g.items():
            if gk[0] in 'SPF' and 'cut' not in s and 'joined' not in s: continue
            ok=[a for a in as_ if (s,a) in B]; bad=[a for a in as_ if (s,a) in X]
            if ok and bad: tot['SOME ORDERS REFUSE']+=1; print('ORDERS',st,s,'ok',ok,'refuse',bad,X[s,bad[0]][:200])
            sh={re.sub(r'vol=(\d+\.\d{5})\d*',r'\1',B[s,a]) for a in ok}
            if len(sh)>1: tot['SHAPES DIFFER']+=1; print('SHAPES',st,s,sh)
            nm={}
            for a in ok: nm.setdefault(tuple(sorted((n(x),n(y[0]),y[1]) for x,y in N[s,a].items())),[]).append(a)
            tot['groups']+=1
            if len(nm)>1:
                tot['NAMES DIFFER']+=1; ks2=list(nm); d=set(ks2[0])^set(ks2[1]); print('NAMES',st,s,list(nm.values()),len(d),[x for x in sorted(d)][:2] if '-v' in sys.argv else '')
    for k,x in X.items(): refs[re.sub(r'<\d+>|\d+v\d+|[0-9a-f]{12}|-?\d+\.?\d*(e-?\d+)?','#',x)[:190]].append((st,)+k)
    for s,x in P.items(): refs['PANIC '+re.sub(r'\d+','#',x)[:160]].append((st,s))
    if '-y' in sys.argv:
        for p in Yl: print(p)
print(dict(tot))
if '-x' in sys.argv:
    for x,ks in sorted(refs.items(),key=lambda q:-len(q[1])): print(len(ks),x,ks[:3])
