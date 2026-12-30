"""unite.py <build> <set>..: the name of each point by the assembly's cut and by the union's cut, without nodes and reads"""
import glob,re,collections,sys
def core(s): return re.sub(r' of node <\d+>','',re.sub(r', through read [0-9a-f]{12} at node <\d+>','',s))
b=sys.argv[1]; c=collections.Counter(); ex=[]
for s in sys.argv[2:]:
    V=collections.defaultdict(lambda:collections.defaultdict(dict))
    for f in glob.glob(f'o-{b}-{s}-?.txt'):
        for l in open(f):
            p=l.rstrip('\n').split('\t')
            if p[0]=='N' and p[5][0]=='V':
                for q in p[5].split('|'): V[p[1]][p[2]].setdefault(q,[]).append(core(p[4]))
    for sc,a in V.items():
        k=next((x for x in a if x not in('=Svv','=Slist') and x[1]=='S'),None)
        if not k or '=Svv' not in a: continue
        for q in a[k]:
            if q not in a['=Svv']: c['no vertex']+=1; continue
            x,y=sorted(a[k][q]),sorted(a['=Svv'][q]); w=lambda n:' '.join(re.findall(r'leaves|enters|meets from outside|meets from inside|entering|leaving|joined',' '.join(n)))
            if x==y: c['same']+=1
            else: c['differ: assembly "%s", union "%s"'%(w(x)[:60],w(y)[:60])]+=1; ex.append((sc,q,x[0][:300],y[0][:300]))
for x in c.most_common(14): print(x)
for e in ex[:int(8)]: print(e)
