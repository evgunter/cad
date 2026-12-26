import math,matplotlib; matplotlib.use('Agg'); import matplotlib.pyplot as plt
f,ax=plt.subplots(1,4,figsize=(13,3.6),gridspec_kw=dict(wspace=.12))
def P(w,a=50,b=40):
    x=(w*w+a*a-b*b)/(2*w); h=a*a-x*x; return x,(math.sqrt(h) if h>0 else 0)
T=[(60,"w = 60, as drawn"),(85,"w = 85: follows"),(90,"w = 90: the two solutions meet"),(95,"w = 95: refused, no triangle")]
for x,(w,t) in zip(ax,T):
    x.set_xlim(-6,101); x.set_ylim(-46,46); x.set_aspect('equal'); x.axis('off'); x.set_title(t,fontsize=11)
    x.plot([0,w],[0,0],'k-',lw=2); x.text(w/2,-9 if w!=90 else -9,f"{w}",ha='center',color='k')
    if w<95:
        px,py=P(w)
        x.plot([0,px,w],[0,-py,0],'--',color='0.6',lw=1.5)
        x.plot([0,px,w],[0,py,0],'-',color='#1f5fa8',lw=2.2); x.plot(px,py,'o',color='#1f5fa8')
        if w<90:
            x.text(px,py+4,'P',ha='center',color='#1f5fa8'); x.text(px,-py-10,'other solution',ha='center',color='0.45',fontsize=9)
            x.text(px/2-7,py/2+3,'50',color='#1f5fa8'); x.text((px+w)/2+2,py/2+3,'40',color='#1f5fa8')
    else:
        x.plot([0,50],[0,1.2],'-',color='#b03a2e',lw=2.2); x.plot([95,55],[0,1.2],'-',color='#b03a2e',lw=2.2)
        x.text(47,6,'50 + 40 < 95',ha='center',color='#b03a2e')
f.savefig('/tmp/claude-0/s/352573490577/scratchpad/pic/triangle.png',dpi=130,bbox_inches='tight',facecolor='white')
