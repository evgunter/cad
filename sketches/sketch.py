import numpy as np, matplotlib; matplotlib.use("Agg"); import matplotlib.pyplot as plt
from matplotlib.patches import Polygon
fig,ax=plt.subplots(1,2,figsize=(11,3.3),dpi=200)
a=ax[0]; t=0.30
def line(p,d,L0,L1): return [p[0]+d[0]*L0,p[0]+d[0]*L1],[p[1]+d[1]*L0,p[1]+d[1]*L1]
d1=np.array([np.cos(t/2),np.sin(t/2)]); d2=np.array([np.cos(t/2),-np.sin(t/2)])
n1=np.array([-d1[1],d1[0]]); n2=np.array([-d2[1],d2[0]]); e=.35
for d,n,c in((d1,n1,'#2b6cb0'),(d2,n2,'#c05621')):
    a.fill(*zip(*[(-4*d+e*n),(4.6*d+e*n),(4.6*d-e*n),(-4*d-e*n)]),color=c,alpha=.13,lw=0)
    a.plot(*line((0,0),d,-4,4.6),color=c,lw=1.8)
tip=e/np.sin(t/2); wid=e/np.cos(t/2)
a.add_patch(Polygon([(tip,0),(0,wid),(-tip,0),(0,-wid)],fc='#68d391',ec='#276749',alpha=.55))
a.plot(0,0,'o',color='k',ms=6); a.annotate('corner built',(0,0),(-1.2,-1.5),arrowprops=dict(arrowstyle='-'),fontsize=9)
a.plot(1.7,.05,'x',color='#c53030',ms=9,mew=2.4); a.annotate('print',(1.7,.05),(1.5,1.15),arrowprops=dict(arrowstyle='-'),fontsize=9)
a.text(-4,1.25,'green: within ε_in\nof both faces',fontsize=8.5,color='#276749'); a.set_title('1. The print is near both faces, and far from where they meet',fontsize=9.5)
b=ax[1]
L=[((0.10,0.0),-0.15),((0,-.02),.75),((-.05,.1),1.6),((.12,.14),2.45)]
c=['#2b6cb0','#c05621','#276749','#6b46c1']
for (p,an),k in zip(L,c): b.plot(*line(p,(np.cos(an),np.sin(an)),-2,2),color=k,lw=1.8)
b.set_xlim(-.75,.75); b.set_ylim(-.34,.36); b.set_title('2. Four faces meet at one corner; their rounded planes do not',fontsize=9.5)
a.set_xlim(-4.2,4.6); a.set_ylim(-1.9,1.9)
for x in ax: x.set_aspect('equal'); x.axis('off')
fig.text(.5,.02,'Sketches in cross-section; the rounding is drawn far larger than it is.',ha='center',fontsize=8,color='#555')
fig.tight_layout(rect=(0,.04,1,1)); fig.savefig('/root/.local/share/cad-work/importgate-design/sketch.png')
