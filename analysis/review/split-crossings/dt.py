import sp,json,math,time,collections
from sp import *
def body(d): return S(d,box(d,(-1,1),(-1,1),(0,1)),cyl(d,.6,2,slid(0,0,-.5)),cyl(d,.05,3,axes_at((0,3,.3),(1,0,0),(0,0,1))))
def go(mk,o,n):
    t=time.time(); r=read(mk,o,n); return {k:(v[-150:] if isinstance(v,str) else 'named, %s'%[sum('"%s"'%w in x[1] and x[0]=='V' and x[1].count('CrossingVertex')==1 for x in h['n']) for h in v for w in ('Outside','Inside')]) for k,v in r.items()},round(time.time()-t,1)
s,c=math.sin(1),math.cos(1); print(go(body,(.6*c,.6*s,0),(c*math.cos(.3),s*math.cos(.3),math.sin(.3))))
