# every size, shank and hole: each mesh vertex on the analytic ISO thread; the hand; points by winding number
from lib import *
rng=np.random.default_rng(3)
sizes=sys.argv[1].split(",") if len(sys.argv)>1 else list(TABLE)
for s in sizes:
    D,Pt=TABLE[s]; f=.05; L=3.3*Pt
    for hole in (False,True):
        t0=time.time()
        doc=newdoc(s)
        if hole:
            H=2.4*Pt; b=plate(doc,"screw.diameter - screw.pitch + 0.05 mm",H,side=2*D)
        else:
            H=6*Pt; b=cyl(doc,"screw.diameter",H)
        ev0=evaluate(doc)
        end,rim=top(doc,b,ev=ev0)
        t=doc.thread(b,end,rim,SCREW,length=L*mm,fit=f*mm,hole=hole)
        ev=evaluate(doc); c=checks(ev,t)
        e=err(ev,t.body)
        if e: print(s,hole,"NOBODY",e[:300],c); continue
        V,T=mesh(ev,t.body,0.004*max(1,D/6))
        r=np.hypot(V[:,0],V[:,1]); z=V[:,2]
        ff=f if hole else -f
        if hole:
            dr=(D-Pt+f)/2
            inner=(r<D/2+.2)&(z>1e-6)&(z<H-1e-6)&(r>dr+1e-6)
            bore=(np.abs(r-dr)<1e-6)
            minr=r.min()
        else:
            inner=(z>H-L+1e-6)&(z<H-1e-6); minr=None
        w=V[inner]
        R=fit_phase(w,D,Pt,ff,1); Lh=fit_phase(w,D,Pt,ff,-1)
        # points
        n=400; q=np.column_stack([np.zeros(n)]*3)
        rr=rng.uniform(D/2-Pt,D/2+.1+.0*Pt,n); th=rng.uniform(0,2*math.pi,n); zz=rng.uniform(.02*H,H*.98,n)
        q=np.column_stack([rr*np.cos(th),rr*np.sin(th),zz])
        wn=winding(V,T,q)
        pr=prof(phase(q,Pt)-R[1],D,Pt,ff)
        if hole:
            want=(rr>np.maximum(pr,(D-Pt+f)/2)); marg=np.minimum(np.abs(rr-pr),np.abs(rr-(D-Pt+f)/2))
        else:
            lim=np.where(zz>H-L,pr,D/2); want=rr<lim; marg=np.minimum(np.abs(rr-lim),np.abs(zz-(H-L)))
        ok=marg>0.02*max(1,D/6)
        bad=np.sum((wn[ok]>.5)!=want[ok])
        # foot of a shank
        foot=None if hole else z[(r<D/2+1e-6)&(r>D/2-1e-6)&(z<H-1e-6)&(z>1e-6)]
        print(s,"hole" if hole else "shank",f"n={len(w)} RH resid {R[0]:.2e} LH resid {Lh[0]:.2e} phase {R[1]:.4f} pts bad {bad}/{ok.sum()}",
          "" if hole else f"foot {set(np.round(foot,6))} want {H-L:.6f}", "minr %s"%minr, "rmax %.6f"%r[inner].max(),"rmin %.6f"%r[inner].min(), f"{time.time()-t0:.1f}s", "ALLOK" if all(x.startswith("OK") for x in c) else c,flush=True)
