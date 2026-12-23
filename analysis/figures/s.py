import matplotlib; matplotlib.use("Agg"); import matplotlib.pyplot as plt, numpy as np
fig,ax=plt.subplots(1,2,figsize=(10,3.3),sharey=True)
for a,c,t in ((ax[0],.45,"rim just above the plane: certified today"),(ax[1],-.45,"rim just below the plane: refused today")):
    a.axhspan(-1,1,color="#dbe7f3"); a.axhline(0,color="#1f5f99",lw=2)
    x=np.linspace(0,10,50); a.plot(x,c+.22*x,color="#b5542b",lw=2.5); a.plot([0],[c],"o",color="k",ms=8)
    a.annotate("the wall's rim\n(the stored edge)",(0,c),(-2.6,2.0 if c>0 else -2.3),arrowprops=dict(arrowstyle="-"),fontsize=9)
    if c<0: a.plot([-c/.22],[0],"x",color="k",ms=10,mew=2); a.annotate("where the stored\nsurfaces exactly meet",(-c/.22,0),(3.2,-2.4),arrowprops=dict(arrowstyle="-"),fontsize=9)
    else: a.text(3.2,-2.2,"the stored surfaces\ndo not meet here",fontsize=9)
    a.text(8.0,.12,"plane",color="#1f5f99",fontsize=9); a.text(7.0,2.6,"wall",color="#b5542b",fontsize=9)
    a.text(-2.7,.6,"within ε",fontsize=8,color="#1f5f99"); a.set_title(t,fontsize=10); a.set_xlim(-2.8,10); a.set_ylim(-3,3); a.set_xticks([]); a.set_yticks([])
fig.text(.5,.01,"Sketch, seen along the edge. Heights hugely exaggerated.",ha="center",fontsize=8); fig.tight_layout(rect=(0,.04,1,1)); fig.savefig("rim.png",dpi=130)
