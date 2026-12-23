import numpy as np, matplotlib; matplotlib.use('Agg')
import matplotlib.pyplot as plt
from matplotlib.patches import Rectangle, Polygon
P=1.0; d=6.0; H=np.sqrt(3)/2*P; rmaj=d/2; rmin=(d-1.25*H)/2
def outline(side,z0,z1,phase=0):
    # ISO basic profile: crest flat P/8 at major, root flat P/4 at minor
    pts=[]; dz=(rmaj-rmin)*np.tan(np.radians(30))
    n0=int(np.floor(z0/P))-1
    for n in range(n0,int(z1/P)+2):
        c=n*P+phase
        for r,z in ((rmin,c-P/16-dz),(rmaj,c-P/16),(rmaj,c+P/16),(rmin,c+P/16+dz)): pts.append((z,r))
    z=np.array([p[0] for p in pts]); r=np.array([p[1] for p in pts])
    zz=np.linspace(z0,z1,1400); return zz,np.interp(zz,z,r)
fig,ax=plt.subplots(1,3,figsize=(11,4.6),gridspec_kw=dict(width_ratios=[1,1,1.15]))
grey='#c9ced6'; cut='#e07a3f'
# rod
a=ax[0]; L=10; z0=4
a.add_patch(Rectangle((-rmaj,0),d,L,fc=grey,ec='k',lw=1))
for s,ph in ((1,0),(-1,P/2)):
    z,r=outline(s,z0,L,ph); o=rmaj+.12
    a.add_patch(Polygon(np.r_[np.c_[s*r,z],[[s*o,L],[s*o,z0]]],fc=cut,alpha=.75,ec=cut,lw=.8))
a.set_title('A shank minus a die',fontsize=11); a.text(0,1.6,'shank',ha='center'); a.annotate('die: the ring outside\nthe thread, to just past\nits 6 mm',(rmaj,7),(4.0,8.6),arrowprops=dict(arrowstyle='-'),fontsize=8.5,va='center')
# hole
a=ax[1]
a.add_patch(Rectangle((-6,0),12,8,fc=grey,ec='k',lw=1))
z,r=outline(1,1.5,8,0); z2,r2=outline(-1,1.5,8,P/2)
a.add_patch(Polygon(np.r_[np.c_[r,z],np.c_[-r2,z2][::-1]],fc=cut,alpha=.75,ec=cut,lw=.8))
a.set_title('A part minus a tap',fontsize=11); a.text(0,5,'tap: the\nthread itself',ha='center',va='center',fontsize=9); a.text(-4.6,.5,'part',ha='center')
for a,x in ((ax[0],8.8),(ax[1],7)):
    a.plot([0,0],[-.6,10.8],'k-.',lw=.6)
ax[0].set_xlim(-4,9); ax[1].set_xlim(-7,7)
for a in ax[:2]: a.set_ylim(-.8,11); a.set_aspect('equal'); a.axis('off')
ax[2].remove(); a=fig.add_subplot(1,3,3,projection='3d')
u=np.linspace(0,1,120)
# spring
def ribbon(f,c,x0=0):
    C=np.array([f(t) for t in u])
    for k in range(C.shape[1]): a.plot(C[:,k,0]+x0,C[:,k,1],C[:,k,2],color=c,lw=1.1)
    for i in (0,-1):
        q=np.r_[C[i],C[i][:1]]; a.plot(q[:,0]+x0,q[:,1],q[:,2],color='k',lw=1.4)
def spring(t):
    th=2*np.pi*2.5*t; z=2.6*t*2.5
    return [((3+p)*np.cos(th),(3+p)*np.sin(th),z+q) for p,q in ((-.5,-.5),(.5,-.5),(.5,.5),(-.5,.5))]
def square(t):
    th=np.pi*.75*t
    return [(1.4*np.sqrt(2)*np.cos(th+k*np.pi/2),1.4*np.sqrt(2)*np.sin(th+k*np.pi/2),6.5*t) for k in range(4)]
u=np.linspace(0,1,260); ribbon(spring,'#2b6cb0',0); u=np.linspace(0,1,60); ribbon(square,'#2b6cb0',8)
a.plot([0,0],[0,0],[-1,8],'k-.',lw=.6); a.plot([8,8],[0,0],[-1,8],'k-.',lw=.6)
a.set_box_aspect((14,7,8)); a.view_init(18,-70); a.axis('off'); a.set_title('Two more things the same motion makes:\na square-wire spring, a turning square',fontsize=10)
fig.suptitle('Sketches. Left and middle: sections through the axis, M6 × 1, orange is what is removed.',fontsize=9,y=.03)
fig.tight_layout(rect=(0,.04,1,1)); fig.savefig('thread.png',dpi=130)
