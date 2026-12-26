import sys, matplotlib, numpy as np; matplotlib.use('Agg')
import matplotlib.pyplot as plt
A,B,K='#5b6b7d','#c0722f','#b03030'
fig,ax=plt.subplots(1,3,figsize=(14,4.3))
def arr(a,p,q): a.annotate('',q,p,arrowprops=dict(arrowstyle='<->',color=K,lw=1.6,shrinkA=0,shrinkB=0))
def base(a,ext=True):
    a.fill_between([0,4],[0,0],[-1,-1],color='#dfe6ee'); a.plot([0,4],[0,0],color=A,lw=4); a.text(1,-.65,'a',fontsize=14,color=A,weight='bold')
    if ext: a.plot([4,9],[0,0],color=A,lw=1.5,ls='--'); a.text(8.5,-.45,'⟨a⟩',fontsize=13,color=A)
a=ax[0]; base(a); a.set_title('A flat b: min offset = max offset,\nso it has an offset',fontsize=12)
a.fill_between([2.5,6.5],[2,2],[2.9,2.9],color='#f3dfcf'); a.plot([2.5,6.5],[2,2],color=B,lw=4); a.text(4.4,2.3,'b',fontsize=14,color=B,weight='bold')
for x in (2.7,4.5,6.3): arr(a,(x,0),(x,2))
a.text(6.6,.95,'offset',color=K,fontsize=12)
a=ax[1]; base(a); a.set_title('A leaning b: two numbers,\nmin offset and max offset',fontsize=12)
a.plot([2.5,6.5],[1,2.6],color=B,lw=4); a.text(4.2,2.1,'b',fontsize=14,color=B,weight='bold')
arr(a,(2.5,0),(2.5,1)); arr(a,(6.5,0),(6.5,2.6)); a.text(2.65,.4,'min offset',color=K,fontsize=12); a.text(6.65,1.2,'max offset',color=K,fontsize=12)
a=ax[2]; base(a,False); a.set_title('min distance: between the parts as they end',fontsize=12)
t=np.linspace(0,2*np.pi,200); c=(6.4,1.4); r=.95
a.fill(c[0]+r*np.cos(t),c[1]+r*np.sin(t),color='#f3dfcf'); a.plot(c[0]+r*np.cos(t),c[1]+r*np.sin(t),color=B,lw=4); a.text(6.25,1.25,'b',fontsize=14,color=B,weight='bold')
d=np.array(c)-np.array([4,0]); n=d/np.hypot(*d); q=np.array(c)-r*n; arr(a,(4,0),tuple(q)); a.text(4.7,.05,'min distance',color=K,fontsize=12)
for a in ax: a.set_xlim(-.3,9.6); a.set_ylim(-1.3,3.4); a.set_aspect('equal'); a.axis('off')
plt.tight_layout(); plt.savefig(sys.argv[1],dpi=130,bbox_inches='tight',pad_inches=.12)
