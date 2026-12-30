# 3-D corner of a convex flat-faced body near the origin; opened face z=0, body below. t=1.
import numpy as np
h=0.02
x=np.arange(-.8,2.4,h)+h/2; z=np.arange(-2.4,0,h)+h/2
X,Y,Z=np.meshgrid(x,x,z,indexing='ij'); P=np.stack([X,Y,Z],-1)
nrm=lambda v:np.array(v,float)/np.linalg.norm(v)
O=np.array([0,0,1.])
def side(ax,lean):  # inward normal of a side through the origin's axis line
    a=np.radians(lean); n=np.zeros(3); n[ax]=np.cos(a); n[2]=-np.sin(a); return n,0.
def build(sides,extra,rule):
    fs=sides+extra
    dep=[P@n-c for n,c in fs]
    B=np.all([d>=0 for d in dep],0)
    out=np.zeros_like(B); cuts=np.ones_like(B); ws=[]
    for (n,c),d in zip(fs,dep):
        w=B&(d<=1)
        up=O-(O@n)*n
        s=np.linalg.norm(up)
        if s<1e-9: ws.append(w); continue
        up/=s
        # a point of the line where the face meets z=0
        q=np.array([n[0],n[1],0]); q=q*c/(q@q)
        e=(P-q)@up<=1e-12
        if rule=='V': w=w&e
        else: cuts&=e|(O@n>=-1e-9) # every strip of a leaning wall bounds everything
        ws.append(w)
    out=np.any(ws,0)
    return out&cuts if rule=='P' else out
def ch(ax,c):  # 45-degree chamfer of leg c along a side/top edge
    n=np.zeros(3); n[ax]=1; n[2]=-1; n=nrm(n); q=np.zeros(3); q[2]=-c; return n,q@n
def cut(c): n=nrm([1,1,-1]); return n,np.array([0,0,-c])@n
for name,s in (('both upright',[side(0,0),side(1,0)]),('5 in / upright',[side(0,5),side(1,0)]),('15 in / 10 out',[side(0,15),side(1,-10)])):
    base=build(s,[],'V')
    for nm,ex in (('chamfer on one',lambda c:[ch(0,c)]),('on both',lambda c:[ch(0,c),ch(1,c)]),('corner cut off',lambda c:[cut(c)])):
        print(name,'|',nm,{r:[round(float((build(s,ex(c),r)^base).sum()*h**3),3) for c in (.02,.1,.2,.4,.8)] for r in 'VP'})
