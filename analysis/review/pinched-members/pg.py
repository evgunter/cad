# the tips of DIFFERENT members at one point of one shared floor: least scenes, with controls
import sys,json,collections
from pi import *
def poly(d,ps,t): return d.insert(Node.extrude(d.insert(Node.polygon([(L(x),L(y)) for x,y in ps])),L(t)))
def wdg(d,a,h=.5,w=.35,r=2.2):   # a wedge on z=0 that rises from its tip at the origin, along azimuth a: only the tip is there
    u=(math.cos(a),math.sin(a),0); v=(-u[1],u[0],0)
    return X(d,placed(d,poly(d,[(0,0),(r,-w),(r,w)],2.),axes_at((0,0,0),u,v)),placed(d,poly(d,[(0,0),(r,-h),(r,0)],2.),axes_at(tuple(-c for c in v),u,(0,0,-1))))

def two(d,gap=0.,z=0.,a2=1.6,join=True,floor=True,w2=None):
    m=[wdg(d,.0),placed(d,wdg(d,a2),slid(gap*math.cos(a2),gap*math.sin(a2),z))]
    if join: m.append(S(d,box(d,(-3,3),(-3,3),(0 if floor else -.2,1)),box(d,(-1.5,1.5),(-1.5,1.5),(-1,2))))
    return m
C={'touch, joined by a flush frame':dict(),'tips .1 apart':dict(gap=.1),'opposite each other':dict(a2=math.pi),'no frame':dict(join=False),'frame .2 lower, floors not flush':dict(floor=False),'second wedge raised .1':dict(z=.1)}
from itertools import permutations
for k,kw in C.items():
    out=[]
    for o in permutations(range(len(two(Doc(),**kw)))):
        d=Doc(); m=two(d,**kw); n=U(d,*[m[i] for i in o]); w,e=where(d,n)
        if e: out.append(('old bug' if 'recorded discard' in e else e[-160:])); continue
        r=sig(d,n,vol=False); out.append(('builds',r['ok'],r['fev'],sum(p!='tie' and max(map(abs,p))<1e-6 for nm,ps in w.items() for p in ps)))
    print(k,'|',collections.Counter(out))
