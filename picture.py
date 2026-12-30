import numpy as np, matplotlib
matplotlib.use('Agg'); import matplotlib.pyplot as plt
from matplotlib.colors import ListedColormap
t=1.0; R=2**.5
X,Y=np.meshgrid(np.linspace(-.25,2.1,1400),np.linspace(-2.2,.25,1460))
def chamfer(L):
    body=(X>=0)&(Y<=0)&(Y<=X-L); d=(X-L-Y)/R; s=(X-L+Y)/R
    ch=body&(d<=t)&(s<=0); side=body&(X<=t)
    today=body&((X<=t)|(d<=t))&(s<=0)
    if L<(1-1/R): today=None
    return body,ch|side,ch|(side&(Y<=-L)),today,[(0,-2.2),(0,-L),(L,0),(2.1,0)]
def rnd(r):
    q=(X<r)&(Y>-r); body=(X>=0)&(Y<=0)&~(q&(np.hypot(X-r,Y+r)>r))
    w=body&(X<=r)&(Y>=-r); side=body&(X<=t)
    a=np.linspace(np.pi,np.pi/2,40)
    return body,w|side,w|(side&(Y<=-r)),None,[(0,-2.2)]+[(r+r*np.cos(u),-r+r*np.sin(u)) for u in a]+[(2.1,0)]
cases=[('chamfer, leg 0.2 t',chamfer(.2)),('chamfer, leg 0.4 t',chamfer(.4)),('chamfer, leg 0.7 t',chamfer(.7)),('round, radius 0.4 t',rnd(.4))]
rows=['proposal:\nthe side runs on\nto the opening','A: the side ends\nat its own edge','B: the chamfer\'s end\ncuts the side too\n(the draft code)']
f,ax=plt.subplots(3,4,figsize=(12,9.6),facecolor='white')
for c,(n,v) in enumerate(cases):
    for r in range(3):
        a=ax[r,c]; m=v[1+r]
        if m is None: a.text(.9,-1.1,'refused',ha='center',fontsize=14,color='#a33')
        else: a.contourf(X,Y,m.astype(float),levels=[.5,1.5],colors=['#6f9fc8']); a.contour(X,Y,m.astype(float),levels=[.5],colors=['#1d3f5e'],linewidths=1.6)
        p=np.array(v[4]); a.plot(p[:,0],p[:,1],'--',color='#888',lw=1)
        a.set_aspect('equal'); a.set_xlim(-.25,2.1); a.set_ylim(-2.2,.3); a.set_xticks([]); a.set_yticks([])
        for q in a.spines.values(): q.set_visible(False)
        if r==0: a.set_title(n,fontsize=13)
        if c==0: a.set_ylabel(rows[r],fontsize=12,rotation=0,ha='right',va='center',labelpad=12)
a=ax[0,0]; a.annotate('',(0,-1.8),(1,-1.8),arrowprops=dict(arrowstyle='<->',color='white')); a.text(.5,-1.72,'t',color='white',ha='center',fontsize=13); a.text(1.55,.08,'opened face',ha='center',fontsize=9,color='#666'); a.text(1.55,-1.2,'hollow',ha='center',fontsize=10,color='#666')
f.text(.5,.02,'Sections through the left wall of a block opened at its top, square mode, drawn to scale. Blue is the wall. Dashed is the outline of the block.',ha='center',fontsize=10.5)
f.subplots_adjust(left=.17,right=.99,top=.95,bottom=.06,wspace=.05,hspace=.06); f.savefig('/tmp/claude-0/s/450093564000/scratchpad/fork-wall/wall.png',dpi=130)
