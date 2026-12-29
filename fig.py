import matplotlib; matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import Circle, Rectangle
fig,ax=plt.subplots(1,3,figsize=(12,4.8))
T=["1. Two equal rods, intersected:\ncorners P and Q fit one description","2. A block cuts Q off.\nYou select P, the corner that is left","3. The block is moved to the top.\nP is gone"]
for i,a in enumerate(ax):
    c=Circle((0,0),1,fc="#c9d8ea",ec="#24435f",lw=2); a.add_patch(c)
    if i:
        y=-1.35 if i==1 else .3
        a.add_patch(Rectangle((-1.35,y),2.7,1.05,fc="white",ec="#999",ls="--",lw=1.3,zorder=3))
        th=Circle((0,0),1,fill=False,ec="#bbb",ls=":",lw=1.3,zorder=4); a.add_patch(th)
        a.text(0,y+.42,"block",ha="center",color="#777",zorder=5,fontsize=11)
        h=(1-.09)**.5; yy=-.3 if i==1 else .3
        a.plot([-h,h],[yy,yy],color="#24435f",lw=2,zorder=5)
    if i<2: a.plot(0,1,"o",ms=12 if i else 8,color="#d1600a" if i else "#24435f",zorder=6); a.text(.12,1.1,"P",fontsize=14,color="#d1600a" if i else "#24435f")
    if i==0: a.plot(0,-1,"o",ms=8,color="#24435f"); a.text(.12,-1.3,"Q",fontsize=14,color="#24435f")
    if i==2:
        a.plot(0,-1,"o",ms=12,color="#c00",zorder=6)
        a.text(0,-1.42,"today the selection is here, at Q",ha="center",color="#c00",fontsize=11)
    a.set_title(T[i],fontsize=12); a.set_xlim(-1.6,1.6); a.set_ylim(-1.65,1.5); a.set_aspect("equal"); a.axis("off")
plt.subplots_adjust(top=.84,bottom=.02,left=.01,right=.99); plt.savefig("corner.png",dpi=130)
