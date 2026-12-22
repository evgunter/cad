"""Sketch for the spaces PR: a block mated flat on a plate, seen from above; then the plate moves by 50."""
import matplotlib; matplotlib.use('Agg'); import matplotlib.pyplot as plt
from matplotlib.patches import Rectangle as R
fig,ax=plt.subplots(1,3,figsize=(15,4.3),dpi=150)
def draw(a,plate,block,title,ghost=False,frm=None,note=''):
    if ghost: a.add_patch(R((0,0),80,50,fill=False,ec='#999',ls='--',lw=1.2))
    a.add_patch(R((plate,0),80,50,fc='#dfe7ee',ec='#222',lw=1.6)); a.text(plate+76,4,'plate',ha='right',fontsize=12)
    a.add_patch(R((block,20),20,15,fc='#f2c078',ec='#222',lw=1.6)); a.text(block+10,27.5,'block',ha='center',va='center',fontsize=11)
    a.annotate('',(block,-8),(frm,-8),arrowprops=dict(arrowstyle='<->',color='#444',lw=1.2)); a.text((block+frm)/2,-14.5,'x = 30',ha='center',fontsize=11,color='#444')
    a.plot([frm,frm],[-11,0],color='#444',lw=.9); a.plot([block,block],[-11,20],color='#444',lw=.9)
    a.plot(0,0,marker='+',ms=15,mew=2,color='#b03030'); a.text(-3,3,"world's\norigin",ha='right',va='bottom',fontsize=10,color='#b03030')
    a.set_title(title,fontsize=13); a.text(plate+40 if not ghost else plate+40,-27,note,ha='center',fontsize=11.5); a.set_xlim(-28,140); a.set_ylim(-32,58); a.set_aspect('equal'); a.set_axis_off()
draw(ax[0],0,30,'Right after the button, either way',frm=0,note='the same picture')
draw(ax[1],50,80,'Then the plate moves by 50: one group',True,50,"x is still measured from the plate")
draw(ax[2],50,30,'Then the plate moves by 50: two copies',True,0,"x is now measured from the world's origin")
fig.tight_layout(); fig.savefig('pair.png',facecolor='white',bbox_inches='tight',pad_inches=.15)
