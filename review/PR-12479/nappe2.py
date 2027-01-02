from mut import *
o=open('bend/nap2.tsv','w')
for al in (7,20,45):
  for swap in(0,1):
    g='hyp/a%d-spl-lab-z0.step'%al; f=F(g); A=f.adj()
    for e in f.edges():
        s=[f.kind(x) for _,x in A[e]]
        if sorted(s)!=['CONICAL_SURFACE','PLANE']: continue
        a=args(f.r[e]); k=f.curve3(ref(a[3])); c=f.spline(k)
        pa,pb=f.vert(ref(a[1])),f.vert(ref(a[2]))
        if f.kind(k)=='CIRCLE':
            q=args(f.r[k]); ax=args(f.r[ref(q[1])]); cc=f.pt(ref(ax[1])); r=float(q[2]); t0,t1=np.arctan2(pa[1],pa[0]),np.arctan2(pb[1],pb[0]); t1+=2*np.pi*(t1<t0); t=np.linspace(0,1,161); th=t0+(t1-t0)*t; X=cc+r*np.stack([np.cos(th),np.sin(th),0*th],1)
        elif c is not None:
            from st import cev; t=np.linspace(0,1,161); lo,hi=dom(c); X=cev(c,lo+(hi-lo)*t)[0]
            if np.linalg.norm(X[0]-pa)>1e-7: X=X[::-1]
        else: continue
        for h in(3e-9,1e-3,.15,.3):
            f=F(g); Y=X-h*(np.sin(np.pi*t)**2)[:,None]*np.array([0,0,1.]); putcurve(f,e,fitc(Y))
            if swap:
                for i in f.r:
                    if f.kind(i)=='CLOSED_SHELL': L=lst(args(f.r[i])[1]); f.r[i]="CLOSED_SHELL('',(%s))"%','.join(L[::-1])
            p='bend/nq-a%d-%d-%d-%g.step'%(al,swap,e,h); save(f,p); o.write(p+'\n')
