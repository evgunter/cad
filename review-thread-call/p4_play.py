# bolt and nut by the guide's numbers: analytic and by the kernel: intersect at several slides
from lib import *
def scene(f,size="M6",slide="0 mm",spin="0 rad",fn=None):
    doc=newdoc(size); D,Pt=TABLE[size]
    bar=cyl(doc,"screw.diameter",12)
    st=doc.thread(bar,*top(doc,bar),SCREW,length=8*mm,fit=f*mm,hole=False)
    ffn=doc.parse_formula("screw_fit")
    pl=plate(doc,"screw.diameter - screw.pitch + screw_fit",5,side=2.2*D)
    nu=doc.thread(pl,*top(doc,pl),SCREW,length=6*mm,fit=ffn,hole=True)
    return doc,st,nu
for size in ("M6","M8"):
    doc,st,nu=scene(.05,size); ev=evaluate(doc); D,Pt=TABLE[size]
    print(size,checks(ev,st),checks(ev,nu))
    Vs,Ts=mesh(ev,st.body,.002); Vn,Tn=mesh(ev,nu.body,.002)
    rs=np.hypot(Vs[:,0],Vs[:,1]); s=Vs[(Vs[:,2]>4+1e-6)&(Vs[:,2]<12-1e-6)]
    rn=np.hypot(Vn[:,0],Vn[:,1]); dr=(D-Pt+.05)/2
    n=Vn[(Vn[:,2]>1e-6)&(Vn[:,2]<5-1e-6)&(rn<D/2+.2)&(rn>dr+1e-6)]
    a=fit_phase(s,D,Pt,-.05); b=fit_phase(n,D,Pt,.05); print("fits",a,b)
    # spin 0: phase offset of bolt against nut when its end is dz above
    g=np.linspace(0,1,2001)
    R=prof(g,D,Pt,.05)
    def gap(du): return np.min(R-prof(g-du,D,Pt,-.05))
    ax=[du for du in np.linspace(-.1,.1,4001) if gap(du)>=0]
    print("radial gap centred",gap(0),"=> diametral play",2*gap(0),"axial play mm",(max(ax)-min(ax))*Pt)
