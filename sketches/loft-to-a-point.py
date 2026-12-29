import numpy as np, matplotlib; matplotlib.use("Agg")
import matplotlib.pyplot as plt
from mpl_toolkits.mplot3d.art3d import Poly3DCollection
sq=np.array([[-1,-1],[1,-1],[1,1],[-1,1]],float)
ci=np.array([[np.cos(t),np.sin(t)] for t in np.linspace(0,2*np.pi,49)[:-1]])
at=lambda o,z,s=1,d=(0,0):np.c_[o*s+np.array(d),np.full(len(o),z)]
def walls(a,b):
    n=len(a); return [np.array([a[i],a[(i+1)%n],b[(i+1)%n],b[i]]) for i in range(n)]
def tip(a,p):
    n=len(a); return [np.array([a[i],a[(i+1)%n],p]) for i in range(n)]
L=np.array([1,-2,2.5]); L=L/np.linalg.norm(L)
def draw(ax,fs,edges,dots,title,note):
    c=np.mean([f.mean(0) for f in fs],0); cols=[]
    for f in fs:
        n=np.cross(f[1]-f[0],f[2]-f[0]); n=n/(np.linalg.norm(n)+1e-12)
        if n@(f.mean(0)-c)<0:n=-n
        k=.55+.45*max(0,n@L); cols.append((.50*k+.08,.66*k+.08,.85*k+.06))
    ax.add_collection3d(Poly3DCollection(fs,facecolors=cols,edgecolors=cols,linewidths=.3))
    for e in edges: e=np.array(e); ax.plot(*e.T,color="#1d2733",lw=1.4,zorder=9)
    for p in dots: ax.scatter(*p,color="#c2410c",s=34,depthshade=False,zorder=10)
    ax.set_box_aspect((1,1,1.25)); ax.set_xlim(-1.2,1.2); ax.set_ylim(-1.2,1.2); ax.set_zlim(-.1,2.9); ax.view_init(18,-62); ax.set_axis_off()
    ax.set_title(title,fontsize=13,color="#1d2733",y=.98); ax.text2D(.5,.0,note,transform=ax.transAxes,ha="center",va="top",fontsize=10.5,color="#4b5563")
cl=lambda a:np.vstack([a,a[:1]])
f=plt.figure(figsize=(15,5),facecolor="white"); A=[f.add_subplot(1,4,i+1,projection="3d") for i in range(4)]
a=at(sq,0); b=at(sq,2.6,.13,(.35,0))
draw(A[0],walls(a,b)+[b],[cl(b),cl(a)[:3]]+[[a[i],b[i]] for i in(0,1,2)],[],"Today","the end has to be a small outline,\nso it leaves a flat")
p=np.array([.35,0,2.6]); draw(A[1],tip(a,p),[cl(a)[:3]]+[[a[i],p] for i in(0,1,2)],[p],"A square to a point","four flat walls, one vertex, no cap")
a=at(ci,0); p=np.array([.7,0,2.6]); draw(A[2],tip(a,p),[],[p],"A circle to a point","a cone, leaning when the point\nis off the axis")
m=at(sq,1.3,.85); p,q=np.array([0,0,2.7]),np.array([0,0,0.])
draw(A[3],tip(m,p)+tip(m,q),[cl(m)[:3]]+[[m[i],r] for i in(0,1,2) for r in(p,q)],[p,q],"A point at both ends","one outline between two points")
f.subplots_adjust(0,.1,1,.93,0); f.savefig("points.png",dpi=130)
