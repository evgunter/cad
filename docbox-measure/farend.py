import pickle,re,sys
sys.path.insert(0,'/home/user/docbox-scratch/bin')
from span import *
segs=pickle.load(open(sys.argv[1],'rb')); s=segs[int(sys.argv[2])]
V={}  # face -> list of (val u,v brackets, fo u,v, members u,v)
pat=r'[uv]: val=Some\(\((\S+), (\S+)\)\) expr=Some\(\(Some\(Interval\(DInterval \{ lo: (\S+), hi: (\S+), dec: \w+ \}\)\), \[(.*)\]\)\)'
for l in s:
    if l[1]!='VERTEX': continue
    face=l[2].split('=')[1]; rec=[]
    for part in l[4:6]:
        m=re.match(pat,part)
        if not m: rec=None; break
        mem=[float(x) for x in re.findall(r'\], Some\((\S+?)\)\)',m.group(5))]
        rec.append((I(float(m.group(1)),float(m.group(2))),I(float(m.group(3)),float(m.group(4))),mem))
    if rec: V.setdefault('FaceKey('+face.split('(')[1] if '(' in face else face,[]).append(rec)
def close(a,b): return abs(a.lo-b.lo)<1e-9 and abs(a.hi-b.hi)<1e-9
res={'members_decide':0,'members_fail':0,'expr_decides':0,'expr_fails':0,'unmapped':0}; seen=set(); worst=None
for l in s:
    if l[1]!='FAREND': continue
    d=dict(x.split('=',1) for x in l[2:] if '=' in x)
    face=d['face']; cu=tup(d['cell_u']); cv=tup(d['cell_v']); o=ivs(d['o']); e=ivs(d['e'])
    key=(face,cu,cv,str(e)); 
    if key in seen: continue
    seen.add(key)
    verts=V.get(face,[])
    om=[r for r in verts if close(r[0][0],o[0]) and close(r[1][0],o[1])]
    fm=[r for r in verts if close(r[0][0]-o[0],e[0]) and close(r[1][0]-o[1],e[1]) and r not in om]
    if not om or not fm: res['unmapped']+=1; continue
    O,F=om[0],fm[0]
    mm=float('inf')
    for t in range(5):
        ox,oy,fx,fy=O[0][2][t],O[1][2][t],F[0][2][t],F[1][2][t]
        ex,ey=fx-ox,fy-oy; L=(ex*ex+ey*ey)**.5
        for u in cu:
            for v in cv:
                al=((u-ox)*ex+(v-oy)*ey)/L; mm=min(mm,L-al)
    res['members_decide' if mm>1e-8 else 'members_fail']+=1
    ox,oy,fx,fy=O[0][1],O[1][1],F[0][1],F[1][1]
    ee=[fx-ox,fy-oy]; L=(ee[0].sq()+ee[1].sq()).sqrt()
    al=((I(*cu)-ox)*ee[0]+(I(*cv)-oy)*ee[1])/L; r=L-al
    res['expr_decides' if r.lo>1e-8 else 'expr_fails']+=1
    if worst is None or mm<worst[0]: worst=(mm,face,cu,cv,'main l-along',d['l'][-50:],d['along'][-50:],'expr',r)
print(len(seen),'distinct',res); print(worst)
