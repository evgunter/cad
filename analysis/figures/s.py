import matplotlib; matplotlib.use("Agg"); import matplotlib.pyplot as plt, numpy as np
fig,ax=plt.subplots(figsize=(8.5,3.9))
B="#1f5f99"; O="#b5542b"
z=np.linspace(0,10,300)
ax.plot([-6,0],[0,0],color=B,lw=4,solid_capstyle="butt"); ax.plot([0,10],[0,0],color=B,lw=1.5,ls="--")
w=.032*z**2.2*(1-0.0*z); ax.plot(z,w,color=O,lw=3)
s=.10*(z-5.3)**2; m=(z>2.6)&(z<8.3); ax.plot(z[m],s[m],color=O,lw=1.3,ls=":")
ax.plot([0],[0],"o",color="k",ms=8); ax.plot([5.3],[0],"x",color="k",ms=10,mew=2)
ax.annotate("the rim: the cylinder's face ends here,\nand the wall starts, tangent to it at one point",(0,0),(-5.6,2.1),arrowprops=dict(arrowstyle="-"),fontsize=9)
ax.annotate("one side of the wall touches the cylinder's\nsurface here, 5 cm past the end of its face",(5.3,0),(1.6,-1.9),arrowprops=dict(arrowstyle="-"),fontsize=9)
ax.text(-4.6,-.65,"cylinder's face (the neck)",color=B,fontsize=9); ax.text(7.0,-.65,"its surface, running on",color=B,fontsize=9)
ax.text(8.0,4.0,"lofted wall",color=O,fontsize=9,ha="right"); ax.text(8.35,.75,"its side",color=O,fontsize=9)
ax.set_xlim(-6.2,10.6); ax.set_ylim(-2.4,5.2); ax.axis("off")
fig.text(.5,.02,"Sketch, seen from the side, along the neck. Not to scale.",ha="center",fontsize=8); fig.tight_layout(rect=(0,.04,1,1)); fig.savefig("graze.png",dpi=200)
