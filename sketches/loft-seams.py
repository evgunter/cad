import numpy as np, matplotlib; matplotlib.use('Agg'); import matplotlib.pyplot as plt
from mpl_toolkits.mplot3d.art3d import Line3DCollection
R=np.array([[-20,-15],[20,-15],[20,15],[-20,15.]]); r=8.;H=26.
q=np.linspace(0,1,41)
def arc(a,t): return r*np.stack([np.cos(a+t*np.pi/2),np.sin(a+t*np.pi/2)],-1)
def turn(ph,k):
    a=np.radians(ph)+k*np.pi/2; T=r*np.sqrt(2)*np.array([-np.sin(a),np.cos(a)])
    A1=R[k]-R[k-1];B1=R[(k+1)%4]-R[k];d=np.append(R[k]-r*np.array([np.cos(a),np.sin(a)]),H)
    v=np.linspace(0,1,2001)[:,None]
    A=(1-v)*T+v*A1;B=(1-v)*T+v*B1
    # sine numerator det[A,B,d]: A,B are horizontal, so it is H*(A x B)
    s=A[:,0]*B[:,1]-A[:,1]*B[:,0]; s[0]=s[1]; return v[:,0],s,A,B
cases=[(-135,'No turn','builds today and after'),(-30,'Flat turn','refused today; builds after'),(0,'Pinch','refused today and after'),(45,'Fold','refused today and after')]
f=plt.figure(figsize=(15,8.2))
for j,(ph,n,w) in enumerate(cases):
    ax=f.add_subplot(2,4,j+1,projection='3d')
    for k in range(4):
        a=np.radians(ph)+k*np.pi/2;C=arc(a,q);E=R[k]+q[:,None]*(R[(k+1)%4]-R[k]);V=np.linspace(0,1,21)[:,None,None]
        P=(1-V)*C+V*E; Z=np.broadcast_to(V[...,0]*-H+H,P.shape[:2])
        ax.plot_surface(P[...,0],P[...,1],Z,color='#9db4c8',alpha=.45,linewidth=0,shade=True)
        ax.plot(*C.T,H,color='.35',lw=1);ax.plot(*E.T,0,color='.35',lw=1)
        v,s,_,_=turn(ph,k);p0=arc(a,0.);X=(1-v[:,None])*p0+v[:,None]*R[k]
        for sg,c in((1,'#c2410c'),(-1,'#1d4ed8')):
            m=np.sign(s)==sg; ax.plot(np.where(m,X[:,0],np.nan),np.where(m,X[:,1],np.nan),H-v*H,color=c,lw=2.6)
        i=np.where(np.diff(np.sign(s[1:]))!=0)[0]
        for t in i: ax.scatter(*X[t+1],H-v[t+1]*H,color='k',s=26,zorder=9)
    ax.set_title(f'{n}\n{w}',fontsize=12);ax.set_axis_off();ax.view_init(32,-62);ax.set_box_aspect((40,30,26),zoom=1.0)
    b=f.add_subplot(2,4,j+5);h=.25
    for k in range(4):
        a=np.radians(ph)+k*np.pi/2;P=(1-h)*arc(a,q)+h*(R[k]+q[:,None]*(R[(k+1)%4]-R[k]));b.plot(*P.T,lw=2,color=['#1d4ed8','#c2410c','#15803d','#7e22ce'][k])
    b.set_aspect('equal',adjustable='datalim');b.margins(.12);b.set_xticks([]);b.set_yticks([]);b.set_xlabel(f'first joint at {ph}°',fontsize=11)
f.text(.5,.985,'Sketch, not a render: a 40 × 30 rectangle to a circle of radius 8 written as four arcs, joined in order',ha='center',va='top',fontsize=13)
f.text(.5,.945,'Seams: orange convex, blue concave, black dot where the sign changes',ha='center',va='top',fontsize=11)
f.text(.5,.015,'Bottom row: the level cross-section a quarter of the way from the circle to the rectangle, one colour for each wall (each at its own scale)',ha='center',fontsize=11)
f.subplots_adjust(left=.01,right=.99,top=.87,bottom=.08,wspace=.04,hspace=.05);f.savefig('seams.png',dpi=110)
for ph,*_ in cases: print(ph,[[round(turn(ph,k)[0][t+1],3) for t in np.where(np.diff(np.sign(turn(ph,k)[1][1:]))!=0)[0]] for k in range(4)])
