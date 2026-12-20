import pickle,re,sys
sys.path.insert(0,'/home/user/docbox-scratch/bin')
from span import *
segs=pickle.load(open(sys.argv[1],'rb')); s=segs[int(sys.argv[2])]
# value bracket -> (fo, members)
M={}
for l in s:
    if l[1]!='VERTEX': continue
    for part in l[4:6]:
        m=re.match(r'[uv]: val=Some\(\((\S+), (\S+)\)\) expr=Some\(\(Some\(Interval\(DInterval \{ lo: (\S+), hi: (\S+), dec: \w+ \}\)\), \[(.*)\]\)\)',part)
        if not m: continue
        key=(round(float(m.group(1)),9),round(float(m.group(2)),9))
        mem=[float(x) for x in re.findall(r'\], Some\((\S+?)\)\)',m.group(5))]
        M[key]=(I(float(m.group(3)),float(m.group(4))),mem)
def look(iv):
    k=(round(iv.lo,9),round(iv.hi,9))
    if k in M: return M[k]
    if iv.lo==iv.hi: return (iv,[iv.lo]*5)
    return None
def cellcorners(cu,cv): return [(a,b) for a in cu for b in cv]
res={'decides_members':0,'member_fail':0,'expr_decides':0,'expr_fails':0,'unmapped':0}
seen=set(); worst=None; ex=[]
for l in s:
    if l[1]!='ALONG': continue
    d=dict(x.split('=',1) for x in l[2:] if '=' in x)
    cu=tup(d['cell_u']); cv=tup(d['cell_v'])
    pq=ivs(d['p'])+ivs(d['q'])
    key=(d['face'],cu,cv)
    if key in seen: continue
    seen.add(key)
    maps=[look(v) for v in pq]
    if any(m is None for m in maps): res['unmapped']+=1; continue
    # members
    mm=float('inf')
    for t in range(5):
        px,py,qx,qy=[m[1][t] for m in maps]
        ax,ay=qx-px,qy-py; L2=ax*ax+ay*ay; L=L2**.5
        for (u,v) in cellcorners(cu,cv):
            x=((u-px)*ax+(v-py)*ay)/L2
            mm=min(mm, min(x*L,(1-x)*L))
    if mm>1e-8: res['decides_members']+=1
    else: res['member_fail']+=1
    # expression enclosures, main's formula in interval arithmetic
    px,py,qx,qy=[m[0] for m in maps]
    a=[qx-px,qy-py]; len2=a[0].sq()+a[1].sq(); ln=len2.sqrt()
    du=[I(cu[0],cu[1])-px, I(cv[0],cv[1])-py]
    x=(du[0]*a[0]+du[1]*a[1])/len2
    inside=(x*ln).min((1-x)*ln)
    if inside.lo>1e-8: res['expr_decides']+=1
    else: res['expr_fails']+=1
    if len(ex)<3: ex.append((d['face'],cu,cv,'main inside',d['inside'][-60:],'member min',round(mm,4),'expr-ends inside',inside))
    if worst is None or mm<worst[0]: worst=(mm,d['face'],cu,cv)
print(len(seen),'distinct refusing cells',res); print('least member margin',worst)
for e in ex: print(e)
