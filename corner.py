import numpy as np, matplotlib; matplotlib.use('Agg'); import matplotlib.pyplot as plt
from mpl_toolkits.mplot3d.art3d import Poly3DCollection, Line3DCollection
N=8; L=2.4; bot=-.9; n=round(L*N); h=1/N
def H(p,q,rule):
    def f(x,y,cx,cy):   # height at corner (x,y) of the cell with centre (cx,cy)
        ina,inb=cx<1,cy<1
        if ina and not inb: return p*x
        if inb and not ina: return q*y
        a,b=p*x,q*y
        if rule=='joint': return a if cy>cx or (cy==cx and x<=y and False) else b
        if rule=='union': return a if p*cx>q*cy else b
        return sorted([a,b,0.])[1]
    return f
def tris():
    for i in range(n):
        for j in range(n):
            x0,y0=i*h,j*h; x1,y1=x0+h,y0+h
            yield [(x0,y0),(x1,y0),(x1,y1)]; yield [(x0,y0),(x1,y1),(x0,y1)]
def draw(ax,p,q,rule):
    f=H(p,q,rule); P=[];C=[];edges={}
    li=np.array([.25,.45,.85]); li/=np.linalg.norm(li)
    def add(pts,base,key):
        a=np.array(pts); m=np.cross(a[1]-a[0],a[2]-a[0]); l=np.linalg.norm(m)
        if l<1e-9: return
        m=abs(m@li)/l; P.append(pts); C.append(np.clip(np.array(base)*(.45+.6*m),0,1))
    top=(.56,.70,.85); side=(.56,.70,.85); step=(.88,.45,.35); keptc=(.80,.84,.88)
    for t in tris():
        cx=sum(a for a,_ in t)/3; cy=sum(b for _,b in t)/3
        if cx>1 and cy>1: continue
        pts=[(x,y,f(x,y,cx,cy)) for x,y in t]; add(pts,top,0)
        for k in range(3):
            a,b=t[k],t[(k+1)%3]; edges.setdefault(frozenset((tuple(np.round(a,6)),tuple(np.round(b,6)))),[]).append((a,b,f(*a,cx,cy),f(*b,cx,cy)))
    for e,ls in edges.items():
        (a,b,za,zb)=ls[0]
        if len(ls)==1:
            if max(a[0],b[0])>=L-1e-6 and abs(a[0]-b[0])<1e-9 or max(a[1],b[1])>=L-1e-6 and abs(a[1]-b[1])<1e-9: col=(.7,.7,.7)
            else: col=keptc
            add([(*a,bot),(*b,bot),(*b,zb),(*a,za)],col,1)
            LN.append([(*a,za),(*b,zb)])
        else:
            (c,d,zc,zd)=ls[1]
            if np.linalg.norm(np.subtract(a,c))>1e-9: zc,zd=zd,zc
            if abs(za-zc)+abs(zb-zd)>1e-6:
                q4=[(*a,za),(*b,zb),(*b,zd),(*a,zc)]
                q4=[v for i,v in enumerate(q4) if np.linalg.norm(np.subtract(v,q4[i-1]))>1e-9]
                add(q4,step,2); LN.append([(*a,za),(*b,zb)]); LN.append([(*a,zc),(*b,zd)])
    ax.add_collection3d(Poly3DCollection(P,facecolors=C,edgecolors=C,linewidths=.4))
fig=plt.figure(figsize=(12,10.4))
cols=[('Both lean outward alike',.5,.5),('One square to the opening,\none leaning outward',0,.5),('One leaning inward,\none leaning outward',-.5,.5)]
rows=[('The text today:\na step along the joint','joint'),('Both walls whole','union'),('Proposed','median')]
for r,(rn,ru) in enumerate(rows):
    for c,(cn,p,q) in enumerate(cols):
        ax=fig.add_subplot(3,3,3*r+c+1,projection='3d'); LN=[]; draw(ax,p,q,ru)
        ax.view_init(38,38 if False else 215); ax.set_xlim(0.1,2.1); ax.set_ylim(0.1,2.1); ax.set_zlim(-1,1); ax.set_axis_off(); ax.set_box_aspect((1,1,1),zoom=1.45)
        if r==0: ax.set_title(cn,fontsize=13,pad=2)
        if c==0: ax.text2D(-.08,.5,rn,transform=ax.transAxes,rotation=90,va='center',ha='center',fontsize=13,weight='bold' if r==2 else None)
fig.tight_layout(rect=(.02,.03,1,1)); fig.savefig('corner.png',dpi=110)
