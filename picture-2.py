import numpy as np, matplotlib
matplotlib.use('Agg'); import matplotlib.pyplot as plt
R=2**.5
X,Y=np.meshgrid(np.linspace(-1.0,3.2,1680),np.linspace(-2.6,.12,1088))
B0=(X>=0)&(Y<=0)
def lean(a):
    a=np.radians(a); c,s=np.cos(a),np.sin(a); d=X*c-Y*s; b=(d>=0)&(Y<=0); w=(1-s)/c
    m=b&(d<=1); return m, m&(X*s+Y*c<=0), m&((X<=w)|(Y<=-1)), [(-2.6*s/c,-2.6),(0,0),(3.2,0)]
def cham(L,ref):
    b=B0&(Y<=X-L); d=(X-L-Y)/R; side=b&(X<=1); ch=b&(d<=1)
    now=None if ref else side&((X-L+Y)<=0)|ch&((X-L+Y)<=0)
    return side|ch, now, side|(ch&((X<=L+R-1)|(Y<=-1))), [(0,-2.6),(0,-L),(L,0),(3.2,0)]
def rnd(r,ref):
    q=(X<r)&(Y>-r); h=np.hypot(X-r,Y+r); b=B0&~(q&(h>r)); 
    if r<=1: m=b&(X<=1)
    else: m=b&np.where(Y>-r,(X<=r)&(h>=r-1),X<=1)
    a=np.linspace(np.pi,np.pi/2,60)
    return None,(None if ref else m),m,[(0,-2.6)]+[(r+r*np.cos(u),-r+r*np.sin(u)) for u in a]+[(3.2,0)]
cs=[('upright',lean(0)),('leans in 15°',lean(15)),('chamfer, 1.2 t',cham(1.2,False)),('chamfer, 0.5 t',cham(.5,True)),('round, 1.4 t',rnd(1.4,False)),('round, 0.4 t',rnd(.4,True))]
rows=[(2,'Proposal: square\nto the opening'),(1,'A: square to the wall\n(agreed in #10989),\nand narrow breaks refused'),(0,'Flat, for comparison\n(not changed)')]
f,ax=plt.subplots(3,6,figsize=(16,6.9),facecolor='white')
for c,(n,v) in enumerate(cs):
    for r,(k,lab) in enumerate(rows):
        a=ax[r,c]; m=v[k]
        if m is None: a.text(1.3,-1.3,'refused',ha='center',fontsize=14,color='#a33')
        else: a.contourf(X,Y,m.astype(float),levels=[.5,1.5],colors=['#6f9fc8']); a.contour(X,Y,m.astype(float),levels=[.5],colors=['#1d3f5e'],linewidths=1.5)
        p=np.array(v[3]); a.plot(p[:,0],p[:,1],'--',color='#888',lw=1)
        a.set_aspect('equal'); a.set_xlim(-.85,3.0); a.set_ylim(-2.5,.15); a.set_xticks([]); a.set_yticks([])
        for q in a.spines.values(): q.set_visible(False)
        if r==0: a.set_title(n,fontsize=13)
        if c==0: a.set_ylabel(lab,fontsize=12,rotation=0,ha='right',va='center',labelpad=10)
a=ax[0,0]; a.annotate('',(0,-2.1),(1,-2.1),arrowprops=dict(arrowstyle='<->',color='white')); a.text(.5,-2.0,'t',color='white',ha='center',fontsize=13); a.text(2.0,-.35,'opened face',ha='center',fontsize=9,color='#666'); a.text(2.0,-1.5,'hollow',ha='center',fontsize=10,color='#666')
f.text(.55,.015,'Sections through the left wall of a block opened at its top, drawn to scale. Blue is the wall, dashed the outline of the block.',ha='center',fontsize=11)
f.subplots_adjust(left=.15,right=.995,top=.94,bottom=.05,wspace=.03,hspace=.03); f.savefig('/tmp/claude-0/s/450093564000/scratchpad/fork-wall/square.png',dpi=110)
