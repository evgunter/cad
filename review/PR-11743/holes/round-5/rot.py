"""a file whose whole-loop edge E starts D metres past the point K on its own curve (the same curve, cut and joined again)"""
from mut import *
def insert(c,t,r):
    p,U,P,w=c[:4]; U=list(U); Q=[np.append(a*b,b) for a,b in zip(P,w)]
    for _ in range(r):
        k=int(np.searchsorted(U,t,"right")-1); N=[]
        s=sum(x==t for x in U)
        for i in range(len(Q)+1):
            if i<=k-p: N.append(Q[i])
            elif i>k-s: N.append(Q[i-1])
            else:
                a=(t-U[i])/(U[i+p]-U[i]); N.append(a*Q[i]+(1-a)*Q[i-1])
        Q=N; U=U[:k+1]+[t]+U[k+1:]
    Q=np.array(Q); return p,np.array(U),Q[:,:3]/Q[:,3:],Q[:,3]
def rotated(src,dst,e,K,d):
    f=F(src); a=args(f.r[e]); assert a[1]==a[2]; ci=f.curve3(ref(a[3])); c=f.spline(ci); p=c[0]; lo,hi=dom(c)
    t,_=cfoot(c,np.array(K),n=20000); v=np.linalg.norm(cev(c,t)[1][0]); t=t+d/v
    if t<=lo: t+=hi-lo
    if t>=hi: t-=hi-lo
    m=int((c[1]==t).sum()); q=insert(c,t,p-m); U,P,w=q[1],q[2],q[3]
    k=int(np.searchsorted(U,t,"left")); i=k-1 # the pole at t
    P2=np.vstack([P[i:],P[1:i+1]]); w2=np.concatenate([w[i:],w[1:i+1]])
    U2=np.concatenate([[t]*(p+1),U[U>t][:-1],U[(U>lo)&(U<t)]+(hi-lo),[t+hi-lo]*(p+1)])
    # the join keeps multiplicity p
    assert len(U2)==len(P2)+p+1,(len(U2),len(P2),p)
    X=cev((p,U2,P2,w2),np.linspace(t,t+hi-lo,50))[0]; Y=np.array([cev(c,lo+(s-lo)%(hi-lo))[0][0] for s in np.linspace(t,t+hi-lo,50)]); assert np.abs(X-Y).max()<1e-13,np.abs(X-Y).max()
    new=max(f.r)+1; ids=[]
    g=lambda x:repr(float(x)).replace('e','E') if '.' in repr(float(x)) else repr(float(x)).replace('e','.E')
    for x in P2: f.r[new]="CARTESIAN_POINT('', (%s))"%", ".join(map(g,x)); ids.append(new); new+=1
    u,mu=np.unique(U2,return_counts=True)
    f.r[ci]="( BOUNDED_CURVE() B_SPLINE_CURVE(%d, (%s), .UNSPECIFIED., .F., .F.) B_SPLINE_CURVE_WITH_KNOTS((%s), (%s), .UNSPECIFIED.) CURVE() GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE((%s)) REPRESENTATION_ITEM('') )"%(p,", ".join("#%d"%i for i in ids),", ".join(map(str,mu)),", ".join(map(g,u)),", ".join(map(g,w2)))
    vp=ref(args(f.r[ref(a[1])])[1]); f.r[vp]="CARTESIAN_POINT('', (%s))"%", ".join(map(g,P2[0]))
    dump(dst,f.h,f.r,f.f); return P2[0]
if __name__=="__main__":
    f=F("g9/7.step"); c=f.spline(f.curve3(ref(args(f.r[941])[3]))); lo,hi=dom(c)
    print(rotated("g9/7.step","/tmp/rot7.step",941,cev(c,lo+.3*(hi-lo))[0][0],0.))
