import pickle,re,sys
sys.path.insert(0,'/home/user/docbox-scratch/bin')
from span import *
segs=pickle.load(open(sys.argv[1],'rb')); s=segs[int(sys.argv[2])]
pat=r'[uv]: val=Some\(\((\S+), (\S+)\)\) expr=Some\(\(Some\(Interval\(DInterval \{ lo: (\S+), hi: (\S+), dec: \w+ \}\)\), \[(.*)\]\)\)'
V={}
for l in s:
    if l[1]!='VERTEX': continue
    rec=[]
    for part in l[4:6]:
        m=re.match(pat,part)
        if not m: rec=None; break
        mem=[float(x) for x in re.findall(r'\], Some\((\S+?)\)\)',m.group(5))]
        rec.append((I(float(m.group(1)),float(m.group(2))),I(float(m.group(3)),float(m.group(4))),mem))
    if rec: V[(l[2].split('=')[1],l[3].split('=')[1])]=rec
res={'members_decide':0,'members_straddle':0,'members_off_all':0,'expr_decides':0,'expr_fails':0,'unmapped':0}
seen=set(); bad=[]; worst=None
for l in s:
    if l[1]!='ALONG': continue
    d=dict(x.split('=',1) for x in l[2:] if '=' in x)
    face=d['face']; cu=tup(d['cell_u']); cv=tup(d['cell_v'])
    ends=re.findall(r'VertexKey\((\w+)\)',d['edge'])
    key=(face,cu,cv,tuple(ends))
    if key in seen: continue
    seen.add(key)
    P=ivs(d['p']); Q=ivs(d['q'])
    recs=[V.get((face,f'VertexKey({k})')) for k in ends]
    if None in recs: res['unmapped']+=1; continue
    def mid(i): return (i.lo+i.hi)/2
    def dist(r,pt): return abs(mid(r[0][0])-mid(pt[0]))+abs(mid(r[1][0])-mid(pt[1]))
    rp,rq=(recs if dist(recs[0],P)<=dist(recs[1],P) else recs[::-1])
    mins=[]
    for t in range(5):
        px,py,qx,qy=rp[0][2][t],rp[1][2][t],rq[0][2][t],rq[1][2][t]
        ax,ay=qx-px,qy-py; L2=ax*ax+ay*ay; L=L2**.5
        m=min(min(x*L,(1-x)*L) for x in [((u-px)*ax+(v-py)*ay)/L2 for u in cu for v in cv])
        mins.append(m)
    mm=min(mins); mx=max(mins)
    if mm>1e-8: res['members_decide']+=1
    elif mx>1e-8: res['members_straddle']+=1; bad.append((face,cu,cv,ends,[round(x,4) for x in mins]))
    else: res['members_off_all']+=1
    px,py,qx,qy=rp[0][1],rp[1][1],rq[0][1],rq[1][1]
    a=[qx-px,qy-py]; len2=a[0].sq()+a[1].sq(); ln=len2.sqrt()
    x=((I(*cu)-px)*a[0]+(I(*cv)-py)*a[1])/len2; ins=(x*ln).min((1-x)*ln)
    res['expr_decides' if ins.lo>1e-8 else 'expr_fails']+=1
    if worst is None or mm<worst[0]: worst=(round(mm,5),face,cu,cv,ends,'main',d['inside'][-55:],'expr',ins)
print(len(seen),'distinct',res); print('least',worst)
for b in bad[:4]: print('straddle',b)
