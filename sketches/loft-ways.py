"""Sketch for PR 9154. A convex loop is its corners and arcs in order of outward direction (centre, radius, from, to); a side is the jump between two."""
import numpy as np, matplotlib
matplotlib.use('Agg'); import matplotlib.pyplot as plt
from mpl_toolkits.mplot3d.art3d import Poly3DCollection
rect=lambda a,b,r=0.:[((a-r,b-r),r,0,90),((-a+r,b-r),r,90,180),((-a+r,-b+r),r,180,270),((a-r,-b+r),r,270,360)]
circle=lambda r:[((0,0),r,0,360)]
D=lambda r,y:[((0,y),r,0,180),((-r,y),0.,180,270),((r,y),0.,270,360)]
def at(loop,t,side):
    t=t%360 if not (side<0 and t==360) else 360
    if side<0 and t==0: t=360
    for c,r,a,b in loop:
        if (a<=t<b) if side>0 else (a<t<=b): return np.array(c)+r*np.array([np.cos(np.radians(t)),np.sin(np.radians(t))]),r
FLAT,CONE,DEV,TW='#8fb8de','#f2c078','#a9cfa0','#cbaacb'
def wrap(A,B):
    ev=sorted({x for L in(A,B) for _,_,a,b in L for x in(a%360,b%360)} if len(A)>1 or len(B)>1 else {0}); W=[];S=[]
    for i,t in enumerate(ev):
        a0,b0=at(A,t,-1)[0],at(B,t,-1)[0]; a1,b1=at(A,t,1)[0],at(B,t,1)[0]
        S+=[(a0,b0),(a1,b1)]
        if np.linalg.norm(a1-a0)+np.linalg.norm(b1-b0)>1e-9: W.append((FLAT,np.array([a0,a1]),np.array([b0,b1])))
        u=ev[(i+1)%len(ev)]; u=u if u>t else u+360
        T=np.linspace(t,u,40); ra,rb=at(A,(t+u)/2,1)[1],at(B,(t+u)/2,1)[1]
        def run(L):
            c,r=next((c,r) for c,r,a,b in L if a<=((t+u)/2)%360<b); return np.array([np.array(c)+r*np.array([np.cos(np.radians(x)),np.sin(np.radians(x))]) for x in T])
        if ra or rb: W.append((DEV if ra and rb else CONE,run(A),run(B)))
    return W,S
def nearest(a,b,r):
    R=np.array([[a,-b],[a,b],[-a,b],[-a,-b]],float); g=[np.degrees(np.arctan2(p[1],p[0]))%360 for p in R]; W=[];S=[]
    for k in range(4):
        x,y=g[k],g[(k+1)%4]; y=y if y>x else y+360; T=np.radians(np.linspace(x,y,40)); C=np.c_[r*np.cos(T),r*np.sin(T)]
        W.append((TW,np.linspace(R[k],R[(k+1)%4],40),C)); S.append((R[k],C[0]))
    return W,S
def outline(L):
    p=[]
    for c,r,a,b in L:
        T=np.radians(np.linspace(a,b,60 if r else 1)); p+= [np.array(c)+r*np.array([np.cos(t),np.sin(t)]) for t in T]
    return np.array(p+p[:1])
H=11.; light=np.array([-.35,-.6,.72]); light/=np.linalg.norm(light)
cases=[('rectangle to circle',rect(10,5),circle(4),None),('rounded rectangle to circle',rect(10,5,2.5),circle(4),None),('D to rectangle',rect(9,5),D(4,-1.5),None),('rectangle to circle, as proposed on 12-14:\neach corner to the nearest point',rect(10,5),circle(4),nearest(10,5,4))]
fig=plt.figure(figsize=(17,8.4),dpi=150)
for j,(name,A,B,given) in enumerate(cases):
    W,S=given or wrap(A,B); PA,PB=outline(A),outline(B)
    ax=fig.add_subplot(2,4,j+1,projection='3d',computed_zorder=False); az,el=-62,30
    eye=np.array([np.cos(np.radians(el))*np.cos(np.radians(az)),np.cos(np.radians(el))*np.sin(np.radians(az)),np.sin(np.radians(el))])
    for col,a,b in W:
        base=np.array(matplotlib.colors.to_rgb(col))
        for i in range(len(a)-1):
            q=np.array([[*a[i],0],[*a[i+1],0],[*b[i+1],H],[*b[i],H]]); n=np.cross(q[2]-q[0],q[3]-q[1]); n/=np.linalg.norm(n)+1e-12
            m=q.mean(0); n=n if n@np.array([m[0],m[1],0])>0 else -n
            if n@eye<=0: continue
            ax.add_collection3d(Poly3DCollection([q],facecolor=np.clip(base*(.72+.36*max(n@light,0)),0,1),edgecolor=np.clip(base*(.72+.36*max(n@light,0)),0,1),lw=.4,zorder=2))
    vis=lambda p,q:((q[0]+p[0])*eye[0]+(q[1]+p[1])*eye[1])>-1e-6
    for p,q in S:
        if vis(p,q): ax.plot([p[0],q[0]],[p[1],q[1]],[0,H],color='#222',lw=1.1,zorder=3)
    ax.add_collection3d(Poly3DCollection([np.c_[PB,np.full(len(PB),H)]],facecolor='#eeeeee',edgecolor='#222',lw=1.5,zorder=4))
    for i in range(len(PA)-1):
        if vis(PA[i],PA[i+1]): ax.plot(*np.c_[PA[i:i+2],[0,0]].T,color='#222',lw=1.5,zorder=3)
    ax.set_box_aspect((20,12,12),zoom=1.12); ax.set_xlim(-10,10); ax.set_ylim(-6,6); ax.set_zlim(0,12); ax.set_clip_on(False); ax.view_init(el,az); ax.set_axis_off(); ax.set_title(name,fontsize=12.5,y=1.0)
    ax=fig.add_subplot(2,4,j+5); ax.set_aspect('equal'); ax.set_axis_off(); ax.set_xlim(-10.5,10.5); ax.set_ylim(-5.6,5.6)
    for col,a,b in W: p=np.vstack([a,b[::-1]]); ax.fill(p[:,0],p[:,1],color=col,lw=0)
    ax.fill(PB[:,0],PB[:,1],color='#eeeeee')
    for P in(PA,PB): ax.plot(P[:,0],P[:,1],color='#222',lw=1.6)
    for p,q in S: ax.plot([p[0],q[0]],[p[1],q[1]],color='#222',lw=1.1)
from matplotlib.patches import Patch
fig.legend(handles=[Patch(color=FLAT,label='flat: a side against a point or a parallel side'),Patch(color=CONE,label='cone piece: a corner against an arc'),Patch(color=DEV,label='arc against arc, unrolls flat'),Patch(color=TW,label='twisted, does not unroll')],loc='lower center',ncol=4,frameon=False,fontsize=12)
fig.subplots_adjust(left=.01,right=.99,top=.93,bottom=.07,wspace=.03,hspace=.02); fig.savefig('loft-ways.png',facecolor='white')
