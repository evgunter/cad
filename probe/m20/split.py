import sys,re,collections
def load(tag):
    rows={}; meta={}
    for l in open(f'/root/.local/share/cad-work/boxfinish-m4/tr20/{tag}.err',errors='replace'):
        if l.startswith('[bf-split] interned'):
            meta.update({k:int(v) for k,v in re.findall(r'(\w+)=(\d+)',l)})
        elif l.startswith('[bf-split] '):
            p=l[11:].rstrip('\n').split('\t'); rows[p[0]]={k:int(v) for k,v in (x.split('=') for x in p[1:])}
    leaf=collections.defaultdict(lambda:[0,0.0]); fin=collections.defaultdict(lambda:[0,0.0])
    for l in open(f'/root/.local/share/cad-work/boxfinish-m4/tr20/{tag}.err',errors='replace'):
        if l.startswith('[bf-leaf] box'):
            m=re.search(r'dt_ms=([\d.]+) .*verdict=(\S+)',l); leaf[m.group(2)][0]+=1; leaf[m.group(2)][1]+=float(m.group(1))
        elif l.startswith('[bf-finish] scalar=geom'):
            m=re.search(r'faces=(\d+) verts=(\d+) .*dt_ms=([\d.]+)',l); k=m.group(1)+'f'+m.group(2)+'v'; fin[k][0]+=1; fin[k][1]+=float(m.group(3))
    return rows,meta,leaf,fin
a,b=sys.argv[1],sys.argv[2]
A=load(a);B=load(b)
print('meta',a,A[1],b,B[1])
for i,nm in ((2,'leaf'),(3,'finish')):
    for k in sorted(set(A[i])|set(B[i])):
        print(nm,k,'n',A[i][k][0],B[i][k][0],'s %.1f %.1f'%(A[i][k][1]/1e3,B[i][k][1]/1e3))
tot=lambda R,f:sum(r[f] for r in R.values())/1e9
for f in ('ns','numeric_ns','point_ns','ladder_ns'): print('total',f,'%.1f %.1f'%(tot(A[0],f),tot(B[0],f)))
for f in ('asks','undecided','tier','invalid','refuted','answered'): print('total',f,sum(r[f] for r in A[0].values()),sum(r[f] for r in B[0].values()))
names=sorted(set(A[0])|set(B[0]),key=lambda n:-abs(B[0].get(n,{}).get('ns',0)-A[0].get(n,{}).get('ns',0)))
z=collections.defaultdict(int)
print('%-32s %9s %9s | %7s %7s | pt %6s %6s | lad %6s %6s | tier %6s %6s | und %6s %6s | us/tier-ask %s %s'%('predicate','asksA','asksB','sA','sB','A','B','A','B','A','B','A','B','A','B'))
for n in names[:int(sys.argv[3]) if len(sys.argv)>3 else 25]:
    x=A[0].get(n,z);y=B[0].get(n,z)
    pa=lambda r:(r['point_ns']+r['ladder_ns'])/1e3/r['tier'] if r['tier'] else 0
    print('%-32s %9d %9d | %7.2f %7.2f | pt %6.2f %6.2f | lad %6.2f %6.2f | tier %6d %6d | und %6d %6d | %.0f %.0f'%(n,x['asks'],y['asks'],x['ns']/1e9,y['ns']/1e9,x['point_ns']/1e9,y['point_ns']/1e9,x['ladder_ns']/1e9,y['ladder_ns']/1e9,x['tier'],y['tier'],x['undecided'],y['undecided'],pa(x),pa(y)))
