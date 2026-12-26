import sys, numpy as np, matplotlib; matplotlib.use('Agg')
import matplotlib.pyplot as plt
from matplotlib.patches import Rectangle as R, Polygon as P
A,F,K,W='#5b6b7d','#dfe6ee','#b03030','#c0722f'
fig,ax=plt.subplots(1,2,figsize=(12,4.6),gridspec_kw={'width_ratios':[1,1.25]})
def box(a,x,y,w,h): a.add_patch(R((x,y),w,h,fc=F,ec=A,lw=1.6))
a=ax[0]
box(a,-2.6,-.8,2,1.6); box(a,.6,-.8,2,1.6)
a.plot([0,0],[-2.4,2.4],color=A,lw=1.3,ls='--'); a.plot([0,0],[-.8,.8],color=K,lw=5,solid_capstyle='butt')
for y in (-.8,-.27,.27,.8):
    for s in (-1,1): a.annotate('',xy=(s*.07,y),xytext=(s*.6,y),arrowprops=dict(arrowstyle='->',color=K,lw=1.1))
a.text(.15,2.0,'axis of the bore (endless)',fontsize=11,color=A)
a.text(.15,1.2,'project(bore, onto its axis)',fontsize=11,color=K)
a.set_title('A bore through a plate, cut through:\neach point of its wall goes to the nearest point of the line',fontsize=12)
a.set_xlim(-2.8,3.4)
a=ax[1]; t=np.radians(13)
u=np.array([-np.sin(t),np.cos(t)]); n=np.array([u[1],-u[0]]); c=np.array([1.4,-1.1])
box(a,-.3,-2,.6,1.8); a.plot([0,0],[-2.4,5.8],color=A,lw=1.3,ls='--'); a.plot([0,0],[-2,-.2],color=K,lw=5,solid_capstyle='butt')
a.add_patch(P([c+s*.3*n+v*.9*u for s,v in((-1,-1),(1,-1),(1,1),(-1,1))],fc=F,ec=A,lw=1.6))
p,q=c-1.4*u,c+7*u; a.plot([p[0],q[0]],[p[1],q[1]],color=A,lw=1.3,ls='--')
p,q=c-.9*u,c+.9*u; a.plot([p[0],q[0]],[p[1],q[1]],color=K,lw=5,solid_capstyle='butt')
k=c[0]/np.sin(t); m=c+k*u; a.plot(*m,'o',color=W,ms=9)
a.text(m[0]+.25,m[1]-.05,'min distance(axis, axis) = 0, far from both pins',fontsize=11,color=W,va='center')
a.annotate('',xy=(0.04,q[1]),xytext=(q[0],q[1]),arrowprops=dict(arrowstyle='<->',color=K,lw=1.4))
a.text(1.75,q[1]+.1,'min offset of the red stretch\nfrom the other axis',fontsize=11,color=K,va='center')
a.set_title('Two pins, one leaning (exaggerated)',fontsize=12); a.set_xlim(-1.4,5.6)
for a in ax: a.set_aspect('equal'); a.axis('off')
plt.tight_layout(); plt.savefig(sys.argv[1],dpi=130,bbox_inches='tight',pad_inches=.12)
