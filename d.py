import numpy as np, matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
A_COL, B_COL = "#2b6cb0", "#c05621"
K = 0.9  # half-width of the escalation band, exaggerated
def panel(ax, a, b, title, verdict, shade_arm=None):
    ax.axvspan(-K, K, color="#e2e8f0", zorder=0)
    ax.axhline(0, color="#a0aec0", lw=0.6, ls=":")
    xa = np.linspace(a[0], a[1], 200); ax.plot(xa, 0.12*xa**2, color=A_COL, lw=3, label="face A")
    xb = np.linspace(b[0], b[1], 200); ax.plot(xb, -0.08*xb**2, color=B_COL, lw=3, label="face B")
    ax.plot([0],[0],"ko",ms=7,zorder=5)
    ax.annotate("touch line\n(into the page)", (0,0),(0.15,-1.05),fontsize=8,ha="left",
                arrowprops=dict(arrowstyle="-",lw=0.6))
    if shade_arm:
        for lo,hi in shade_arm:
            ax.plot([lo,hi],[0.9,0.9],color="#2f855a",lw=5,solid_capstyle="butt")
        ax.text(0,1.05,"shared run (lesser of A, B each side)",ha="center",fontsize=8,color="#2f855a")
    ax.set_title(title,fontsize=10,fontweight="bold")
    ax.text(0,-1.75,verdict,ha="center",va="top",fontsize=8.5,wrap=True)
    ax.set_xlim(-3.2,3.2); ax.set_ylim(-2.6,1.8); ax.set_xticks([]); ax.set_yticks([])
    for s in ax.spines.values(): s.set_visible(False)
fig, axs = plt.subplots(1,3,figsize=(13,4.6))
panel(axs[0],(-3,3),(-3,3),"1. definite run (both settled)",
      "both sheets run well past the band on both sides.\nThe sagitta κ·s²/2 at the arm s is read against the band:\nparted → builds; within band → escalates (the offset bore).",
      [(-3,3)])
panel(axs[1],(0,3),(-3,0),"2. Zero run (both settled)",
      "A runs only right, B only left (a seam on the line,\ne.g. half-walls). The lesser run is 0 on each side:\nnothing beside the line, second order not read.\nBuilds on the first order (touch, witness, parallel).")
panel(axs[2],(-0.55,3),(-3,0.55),"3. sliver run (THE QUESTION)",
      "each face ends just past the line on the far side,\ninside the band (here 0.6·Kε). They still overlap in a strip.\nThree-arm (A, recommended): the run is a margin in band → refuses.\nTwo-arm (B): under the band counts as nothing beside → builds.",
      [(-0.55,0.55)])
fig.legend(*axs[0].get_legend_handles_labels(),loc="upper right",fontsize=8.5,frameon=False,ncol=2)
for x,y,c,t,ha in [(-0.55,0.12*0.55**2,A_COL,"A ends\n0.6·Kε left",'right'),(0.55,-0.08*0.55**2,B_COL,"B ends\n0.6·Kε right",'left')]:
    axs[2].plot([x],[y],'|',color=c,ms=14,mew=2.5)
    axs[2].annotate(t,(x,y),(x+(-0.35 if ha=='right' else 0.35),y+(0.55 if ha=='right' else -0.6)),fontsize=7.5,color=c,ha=ha,arrowprops=dict(arrowstyle='-',lw=0.6,color=c))
for ax in axs: ax.text(0,1.62,"escalation band around the line",ha="center",fontsize=7,color="#718096")
fig.suptitle("PR 9384: the arm of a face–face touch's second order is the faces' shared run off the line  (cross-section, scale exaggerated)",fontsize=10.5)
fig.tight_layout(rect=(0,0,1,0.94)); fig.savefig("meet-across.png",dpi=150)
