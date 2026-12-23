import numpy as np
def basis(kn,p,x):
    m=len(kn)-p-1; x=np.atleast_1d(x); N=np.zeros((len(x),len(kn)-1))
    for i in range(len(kn)-1):
        N[:,i]=((x>=kn[i])&(x<kn[i+1])).astype(float)
    last=max(i for i in range(len(kn)-1) if kn[i]<kn[i+1]); N[x>=kn[-1],last]=1
    for q in range(1,p+1):
        M=np.zeros((len(x),len(kn)-1-q))
        for i in range(len(kn)-1-q):
            a=(x-kn[i])/(kn[i+q]-kn[i]) if kn[i+q]>kn[i] else 0
            b=(kn[i+q+1]-x)/(kn[i+q+1]-kn[i+1]) if kn[i+q+1]>kn[i+1] else 0
            M[:,i]=a*N[:,i]+b*N[:,i+1]
        N=M
    return N
class Sp:
    def __init__(s,kn,c,p): s.kn,s.c,s.p=kn,c,p
    def __call__(s,x): return basis(s.kn,s.p,x)@s.c
R=1.2; r=.275
def spine(t): # t in [0,4], rational quarter arcs
    c=[(R,3),(R,3),(R,3),(R,.6)]; on=[(0,3),(R,3+R),(2*R,3),(R,3-R),(0,.6)]
    k=min(int(t),3); s=t-k; a,b,m=map(np.array,(on[k],on[k+1],c[k])); q=a+b-m; w=2**-.5
    B=np.array([(1-s)**2,2*s*(1-s)*w,s*s]); return (B[0]*a+B[1]*q+B[2]*b)/B.sum()
def tang(t): h=1e-6; d=spine(min(t+h,4))-spine(max(t-h,0)); return d/np.linalg.norm(d)
n=13;p=2
ts=np.linspace(0,4,n)
def pts(phi):
    out=[]
    for t in ts:
        x,z=spine(t); tx,tz=tang(t); nn=np.array([tz,-tx]) # start normal +x
        out.append((x+r*np.cos(phi)*nn[0], r*np.sin(phi), z+r*np.cos(phi)*nn[1]))
    return np.array(out)
def skin(phi,par,avg=True):
    P=pts(phi)
    if avg:
        kn=np.r_[[0]*(p+1),[np.mean(par[j:j+p]) for j in range(1,n-p)],[1]*(p+1)]
    A=basis(kn,p,par); return Sp(kn,np.linalg.solve(A,P),p)
import matplotlib; matplotlib.use("Agg"); import matplotlib.pyplot as plt
par=np.linspace(0,1,n); s=skin(np.pi/2,par); v=np.linspace(0,.0125,4001); X=s(v)
z=(X[:,2]-3)*100; x=X[:,0]*1000; off=(np.hypot(X[:,0],X[:,1])-r)*1e6
i=np.where(np.diff(np.sign(x[1:])))[0][0]+1; print("lean deg",np.degrees(np.arctan2(-(x[1]-x[0])/1000,(z[1]-z[0])/100)),"min mm",x.min(),"at cm",z[x.argmin()],"return cm",z[i],"max off um before",off[:i].max())
for q in (6,7,8): print(q,"cm: sideways mm",np.interp(q,z,x),"off um",np.interp(q,z,off))
B="#1f5f99"; O="#b5542b"
fig,(a,b)=plt.subplots(2,1,figsize=(8.6,6.4),sharex=True,gridspec_kw=dict(height_ratios=[1,1],hspace=.42))
for ax in(a,b):
    ax.plot([-2.5,0],[0,0],color=B,lw=5,solid_capstyle="butt"); ax.plot([0,8],[0,0],color=B,lw=1.6,ls="--")
    ax.axvline(0,color="k",lw=.6,alpha=.4); ax.axvline(z[i],color="k",lw=.6,alpha=.4)
    ax.set_xlim(-2.5,8); 
    for k in("top","right"): ax.spines[k].set_visible(False)
a.plot(z,x,color=O,lw=2.4); a.set_ylim(-.45,.95); a.set_ylabel("sideways (mm)")
a.set_title("From the front: the wall's side (orange) and the neck's nearest line (blue)",fontsize=10,loc="left")
a.text(-2.4,.1,"the neck's face",color=B,fontsize=9); a.text(4.35,-.36,"the cylinder's surface, past the face",color=B,fontsize=8.5)
a.annotate("it starts out leaning 1.24°\nthe wrong way",(.8,np.interp(.8,z,x)),(.35,.42),fontsize=9,arrowprops=dict(arrowstyle="-",lw=.7))
a.annotate("the bend brings it back across",(z[i],0),(2.55,.68),fontsize=9,arrowprops=dict(arrowstyle="-",lw=.7))
b.plot(z,off,color=O,lw=2.4); b.set_ylim(-.12,.55); b.set_ylabel("off the surface (µm)")
b.set_title("From beside: how far that side stands off the cylinder's surface",fontsize=10,loc="left")
b.plot([0,z[i]],[0,0],"o",color="k",ms=6)
b.annotate("touch at the rim",(0,0),(-2.3,.24),fontsize=9,arrowprops=dict(arrowstyle="-",lw=.7))
b.annotate("touch 5.2 cm past the end of the face:\nthis one refuses the boolean today",(z[i],0),(1.7,.33),fontsize=9,arrowprops=dict(arrowstyle="-",lw=.7))
b.set_xlabel("along the neck, from the end of its face (cm)")
fig.text(.5,.01,"Drawn from the demo's numbers. The vertical scales are stretched; note mm above and µm below.",ha="center",fontsize=8)
fig.savefig("/tmp/claude-0/s/865177834966/scratchpad/graze2.png",dpi=200,bbox_inches="tight")
