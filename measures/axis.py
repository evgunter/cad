import sys, matplotlib; matplotlib.use('Agg')
import matplotlib.pyplot as plt
from matplotlib.patches import Rectangle as R
A,F,K,W='#5b6b7d','#dfe6ee','#b03030','#c0722f'
fig,ax=plt.subplots(1,3,figsize=(13,4.2))
def line(a): a.plot([0,0],[-2.6,2.6],color=A,lw=1.3,ls='--')
def span(a,y0,y1): a.plot([0,0],[y0,y1],color=K,lw=5,solid_capstyle='butt')
def box(a,x,y,w,h): a.add_patch(R((x,y),w,h,fc=F,ec=A,lw=1.6))
a=ax[0]; box(a,-.6,-1.5,1.2,3); line(a); span(a,-1.5,1.5); a.set_title('A pin: its axis beside the pin\nis also the axis within the solid',fontsize=12)
a=ax[1]; box(a,-2.4,-.8,1.8,1.6); box(a,.6,-.8,1.8,1.6); line(a); span(a,-.8,.8); a.set_title('A bore through a plate: the axis\nmeets no material at all',fontsize=12)
a=ax[2]; a.add_patch(plt.Polygon([(-2.4,1.2),(-.6,1.2),(-.6,-.2),(.6,-.2),(.6,1.2),(2.4,1.2),(2.4,-1.4),(-2.4,-1.4)],fc=F,ec=A,lw=1.6)); line(a); span(a,-.2,1.2); a.plot([0,0],[-1.4,-.2],color=W,lw=5,solid_capstyle='butt'); a.set_title('A blind bore: the axis meets material\nonly under the bore (orange)',fontsize=12)
for a in ax: a.set_xlim(-2.8,2.8); a.set_ylim(-2.7,2.7); a.set_aspect('equal'); a.axis('off')
plt.tight_layout(); plt.savefig(sys.argv[1],dpi=130,bbox_inches='tight',pad_inches=.12)
