"""Sketch for PR 9154: a square and the same square turned by 45 degrees, joined three ways."""
import numpy as np, matplotlib
matplotlib.use('Agg'); import matplotlib.pyplot as plt
from mpl_toolkits.mplot3d.art3d import Poly3DCollection
H=11.; a=5.; TH=45.
light=np.array([-.35,-.6,.72]); light/=np.linalg.norm(light)
az,el=-62,30; eye=np.array([np.cos(np.radians(el))*np.cos(np.radians(az)),np.cos(np.radians(el))*np.sin(np.radians(az)),np.sin(np.radians(el))])
rot=lambda t:np.array([[np.cos(t),-np.sin(t)],[np.sin(t),np.cos(t)]])
sq=np.array([[a,-a],[a,a],[-a,a],[-a,-a]],float); B=sq@rot(np.radians(TH)).T
FLAT,TW,HX='#8fb8de','#cbaacb','#a9cfa0'
def tri(p,q,r): return [[p,q,r]]
def wrap():
    P=[];E=[]
    for k in range(4):
        A0,A1=np.r_[sq[k],0],np.r_[sq[(k+1)%4],0]; T=np.r_[B[k],H]; T1=np.r_[B[(k+1)%4],H]
        # side k of the bottom faces direction 90k, which corner k of the turned square's fan holds; and the reverse
        P+=[(FLAT,[A0,A1,T]),(FLAT,[A1,T1,T])]; E+=[(A0,T),(A1,T)]
    return P,E
def ruled(curve):
    P=[];E=[];N=26
    for k in range(4):
        s=np.linspace(0,1,N)
        c=[np.array([curve(k,z) for z in s]),np.array([curve((k+1)%4,z) for z in s])]; E.append(c[0])
        for i in range(N-1):
            for j in range(8):
                f=lambda i_,u:c[0][i_]*(1-u)+c[1][i_]*u
                P.append((curve.col,[f(i,j/8),f(i,(j+1)/8),f(i+1,(j+1)/8),f(i+1,j/8)]))
    return P,E
def straight(k,z): return np.r_[sq[k]*(1-z)+B[k]*z,H*z]
straight.col=TW
def helix(k,z): return np.r_[rot(np.radians(TH*z))@sq[k],H*z]
helix.col=HX
def mid(name):
    if name=='wrap': 
        from itertools import product
        pts=np.array([(sq[i]+B[j])/2 for i in range(4) for j in(i,(i-1)%4)]); ang=np.argsort(np.arctan2(pts[:,1],pts[:,0])); return pts[ang]
    return np.array([(straight if name=='straight' else helix)(k,.5)[:2] for k in range(4)])
cases=[('wrap: 8 flat triangles',wrap(),'wrap','halfway up: an octagon'),('in_order: 4 twisted walls, straight seams',ruled(straight),'straight','halfway up: a square, 8% smaller'),('a twisted extrude: 4 walls, helical seams',ruled(helix),'helix','halfway up: the same square')]
fig=plt.figure(figsize=(14,8.2),dpi=150)
for j,(title,(P,E),m,sub) in enumerate(cases):
    ax=fig.add_subplot(2,3,j+1,projection='3d',computed_zorder=False)
    for col,q in P:
        q=np.array(q); n=np.cross(q[1]-q[0],q[2]-q[0]) if len(q)==3 else np.cross(q[2]-q[0],q[3]-q[1]); n/=np.linalg.norm(n)+1e-12
        c=q.mean(0); n=n if n@np.array([c[0],c[1],0])>0 else -n
        if n@eye<=0: continue
        f=np.clip(np.array(matplotlib.colors.to_rgb(col))*(.72+.36*max(n@light,0)),0,1)
        ax.add_collection3d(Poly3DCollection([q],facecolor=f,edgecolor='#222' if len(q)==3 else f,lw=1.1 if len(q)==3 else .4,zorder=2+(.5 if len(q)==3 else 0)))
    if m!='wrap':
        for c in E:
            for i in range(len(c)-1):
                r=c[i][:2]
                if r@eye[:2]>0.2: ax.plot(*np.array(c[i:i+2]).T,color='#222',lw=1.2,zorder=3)
    ax.add_collection3d(Poly3DCollection([np.c_[B,np.full(4,H)]],facecolor='#eeeeee',edgecolor='#222',lw=1.5,zorder=4))
    for i in range(4):
        p,q=sq[i],sq[(i+1)%4]
        if (p+q)@eye[:2]>0: ax.plot(*np.c_[[p,q],[0,0]].T,color='#222',lw=1.5,zorder=5)
    ax.set_box_aspect((14,14,11),zoom=1.12); ax.set_xlim(-7,7); ax.set_ylim(-7,7); ax.set_zlim(0,11); ax.view_init(el,az); ax.set_axis_off(); ax.set_title(title,fontsize=13)
    ax=fig.add_subplot(2,3,j+4); ax.set_aspect('equal'); ax.set_axis_off(); ax.set_xlim(-8,8); ax.set_ylim(-9.2,7.5)
    cl=lambda p:np.r_[p,p[:1]]
    ax.plot(*cl(sq).T,color='#999',lw=1.2,ls='--'); ax.plot(*cl(B).T,color='#999',lw=1.2,ls=':')
    M=mid(m); ax.fill(*M.T,color=cases[j][1][0][0][0],alpha=.75); ax.plot(*cl(M).T,color='#222',lw=1.8); ax.text(0,-8.9,sub,ha='center',fontsize=12)
fig.text(.5,.02,'Below: the cross-section halfway up, with the bottom square dashed and the top one dotted',ha='center',fontsize=11,color='#444')
fig.subplots_adjust(left=.01,right=.99,top=.94,bottom=.06,wspace=.02,hspace=.04); fig.savefig('squares.png',facecolor='white')
s=np.linalg.norm(mid('straight')[0])/np.linalg.norm(sq[0]); print('in_order middle scale',s,'cos(22.5)',np.cos(np.radians(22.5)))
O=mid('wrap'); print('octagon corners',len(O),np.round(np.linalg.norm(O,axis=1),3))
