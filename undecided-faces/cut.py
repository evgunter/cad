import sys, matplotlib; matplotlib.use('Agg')
import matplotlib.pyplot as plt
T=5e-5; EPS=1.0
def prof(end): # mm, µm
    x=[0,10,20,end]; z=[0,0,-10*T*1e3]; z.append(z[2]-(end-20)*2*T*1e3); return x,z
# the farthest any corner of the three stands from each face's plane, µm
def held(end):
    x,z=prof(end); out=[]
    for i in range(3):
        m=(z[i+1]-z[i])/(x[i+1]-x[i]); out.append(max(abs(z[k]-(z[i]+m*(x[k]-x[i]))) for k in range(4)))
    return out
print(held(120),held(30))
# drawn, not to scale: a wide face C on the left, then trimmed
fig,ax=plt.subplots(2,1,figsize=(9,5.4),sharex=True)
D=[(0,0),(1.6,0),(3.2,-.32),(9,-2.4)]
import numpy as np
for a,cut in zip(ax,(False,True)):
    P=[np.array(p,float) for p in D]
    if cut: P[3]=P[2]+(P[3]-P[2])*(1.6/5.8)
    xs=[p[0] for p in P]; zs=[p[1] for p in P]
    a.fill_between(xs,zs,-3.2,color='#e9eef4',zorder=0)
    for i,(n,c) in enumerate(zip('ABC',('#3b6ea5','#5b8c5a','#c0722f'))):
        a.plot(xs[i:i+2],zs[i:i+2],color=c,lw=4,solid_capstyle='butt')
        a.text((xs[i]+xs[i+1])/2,(zs[i]+zs[i+1])/2+(.22 if n!='C' or cut else -.62),n,ha='center',va='bottom',fontsize=14,color=c,weight='bold')
    a.plot(xs[1:3],zs[1:3],'o',color='k',ms=5)
    if cut:
        a.plot([xs[3]]*2,[.7,-3.2],color='#b03030',ls='--',lw=1.6); a.text(xs[3]+.12,-2.9,'the cut',color='#b03030',fontsize=12)
        a.annotate('neither A nor B is cut,\nand the edge between them would go',(xs[1],zs[1]),(5.6,-.55),fontsize=12,arrowprops=dict(arrowstyle='->',color='k',connectionstyle='arc3,rad=.25'),va='center')
        a.set_title('After the cut: B\'s plane holds all three within ε, so the three can be one face',fontsize=12,loc='left')
    else:
        a.annotate('5ε off B\'s plane',(xs[3],zs[3]),(7.3,-.55),fontsize=12,arrowprops=dict(arrowstyle='->',color='k'))
        m=(zs[2]-zs[1])/(xs[2]-xs[1]); a.plot([xs[2],9],[zs[2],zs[2]+m*(9-xs[2])],color='#5b8c5a',lw=1,ls=':')
        a.set_title('Before: no one plane holds all three, so they stay three faces',fontsize=12,loc='left')
    a.set_xlim(-.2,9.6); a.set_ylim(-3.2,.95); a.axis('off')
plt.tight_layout(); plt.savefig(sys.argv[1],dpi=130)
