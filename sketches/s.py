import matplotlib; matplotlib.use('Agg')
import matplotlib.pyplot as plt, numpy as np
f,(a,b)=plt.subplots(1,2,figsize=(11,3.9))
ink='#222';fill='#dfe7ef';hi='#b3401f'
# left: two facets, in section
P=[(0,0.0),(4,1.0),(8,1.0),(12,0.0)]
a.fill_between([0,4,8,12],[-1.5]*4,[p[1] for p in P],color=fill,lw=0)
a.plot(*zip(*P),color=ink,lw=2.2)
a.plot([8,12.4],[1,1],'--',color=hi,lw=1.4)
a.annotate('',xy=(12,0),xytext=(12,1),arrowprops=dict(arrowstyle='<->',color=hi,lw=1.4))
a.text(12.2,.5,'the farthest corner:\nmore than ε, less than 10ε',color=hi,fontsize=9.5,va='center')
a.text(6,1.12,'facet A',ha='center',fontsize=10.5); a.text(10.1,.05,'facet B',ha='center',fontsize=10.5)
a.text(8.4,1.12,"A's plane, continued",color=hi,fontsize=9)
a.plot([8],[1],'o',color=ink,ms=4); a.annotate('the edge between them:\nin its right place either way',xy=(8,1),xytext=(3.1,-1.05),fontsize=9.5,arrowprops=dict(arrowstyle='-',color=ink,lw=.8))
a.set_title('Two neighbouring facets, seen along their edge',fontsize=11)
a.set_xlim(-.3,17.6);a.set_ylim(-1.6,1.7);a.axis('off')
# right: half bars from above
from matplotlib.patches import Rectangle
b.add_patch(Rectangle((0,0),5,4,fc=fill,ec=ink,lw=1.8));b.add_patch(Rectangle((5,0),5,4,fc='#eef1e2',ec=ink,lw=1.8))
b.add_patch(Rectangle((4.4,-.5),1.2,5,fc='none',ec=hi,lw=1.8,ls='--'))
b.text(2.1,2,'L: its top\nslopes this way',ha='center',va='center',fontsize=10);b.text(7.9,2,'R: its top\nslopes that way',ha='center',va='center',fontsize=10)
b.text(5,4.7,'the narrow bar',color=hi,ha='center',fontsize=10)
b.text(5,-1.25,'Over the whole width the tops stand clearly apart.\nWithin the narrow bar they stay within ε of one plane.',ha='center',va='center',fontsize=9.5)
b.set_title('The two half-bars, from above',fontsize=11)
b.set_xlim(-.5,10.5);b.set_ylim(-1.9,5.4);b.set_aspect('equal');b.axis('off')
plt.tight_layout();plt.savefig('/tmp/claude-0/s/270476446790/scratchpad/sk/undecided-faces.png',dpi=170)
