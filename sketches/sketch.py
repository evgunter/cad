import numpy as np, matplotlib; matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import Circle, Polygon
def rot(p,a): c,s=np.cos(a),np.sin(a); return p@np.array([[c,s],[-s,c]])
def bolt(ax,a,r=8,d=6):
    t0=np.arcsin(d/r); t=np.linspace(-np.pi-t0,t0,90)  # round head cut by one flat, whose normal is +y
    ax.add_patch(Polygon(rot(np.c_[r*np.cos(t),r*np.sin(t)],a),fc="#cfe0f3",ec="#1f4e8c",lw=1.6))
    x=np.sqrt(r*r-d*d); f=rot(np.array([[-x,d],[x,d]]),a); ax.plot(*f.T,color="#c0392b",lw=3.2)
    n=rot(np.array([[0,d],[0,d+4]]),a); ax.annotate("",n[1],n[0],arrowprops=dict(arrowstyle="->",color="#c0392b",lw=1.6))
def ledge(ax,a,d=14):
    ax.add_patch(Polygon(rot(np.array([[-13,d],[13,d],[13,d+4],[-13,d+4]]),a),fc="#ddd",ec="#555",lw=1))
    f=rot(np.array([[-13,d],[13,d]]),a); ax.plot(*f.T,color="#c0392b",lw=3.2)
fig,axs=plt.subplots(1,3,figsize=(12,4.6))
T=["Rim on rim.\nThe bolt may still turn.","Then the flat and the ledge.\nThe turn is set. The gap is only shown.","The ledge is turned later.\nThe bolt follows, with no edit."]
for i,ax in enumerate(axs):
    l=0 if i<2 else np.radians(-25); b=np.radians(58) if i==0 else l
    ledge(ax,l); bolt(ax,b); ax.add_patch(Circle((0,0),4,fill=False,ec="#1f4e8c",ls="--",lw=1)); ax.plot(0,0,"+",color="#1f4e8c",ms=9)
    if i==0:
        t=np.radians(np.linspace(215,300,30)); ax.plot(10.3*np.cos(t),10.3*np.sin(t),color="#1f4e8c",lw=1.4)
        ax.annotate("",(10.3*np.cos(t[-1]),10.3*np.sin(t[-1])),(10.3*np.cos(t[-3]),10.3*np.sin(t[-3])),arrowprops=dict(arrowstyle="->",color="#1f4e8c"))
    else:
        g=rot(np.array([[-3.5,6],[-3.5,14]]),l); ax.annotate("",g[1],g[0],arrowprops=dict(arrowstyle="<->",color="#333",lw=1)); m=rot(np.array([[-4.2,10.3]]),l)[0]; ax.text(*m,"8 mm",ha="right",va="center",fontsize=11)
    ax.set_title(T[i],fontsize=12); ax.set_xlim(-21,21); ax.set_ylim(-13,26); ax.set_aspect("equal"); ax.axis("off")
fig.text(.5,.02,"Seen along the hole's axis. Blue: the bolt's head with one flat, and its shank (dashed). Grey: the ledge. Red: the two faces picked. A sketch.",ha="center",fontsize=10)
fig.subplots_adjust(left=.02,right=.98,top=.86,bottom=.07,wspace=.03); fig.savefig("pivot-turn.png",dpi=150)
