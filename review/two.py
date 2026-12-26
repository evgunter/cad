# second check, independent of judge.py: plain mpmath, dense walk of the leg against the host's implicit form
import mpmath as mp, sys
mp.mp.dps=60
sys.path.insert(0,__import__('os').path.dirname(__import__('os').path.abspath(__file__)))
import judge as J
eps=mp.mpf(sys.argv[2]); K=10*eps; n=0
for line in open(sys.argv[1]):
    if not line.startswith('L'): continue
    t,f,i,r,fnd,un,l=J.judge(line)
    w=[c for c in fnd if c[0]>10*float(eps) and c[2]>10*float(eps)]
    if f!='VALID' or not w: continue
    n+=1
    if n>6: break
    segs=[J.seg_of(x) for x in line.rstrip().split('|')[4].split(';') if x]; N=len(segs)
    a,b=w[0][3],w[0][4]
    e=a if segs[a][0]!='L' else b; o=b if e==a else a
    v=[mp.mpf(x) for x in segs[e][1]]
    ax,ay,cx,cy,dx,dy,p,q,W=v
    L=mp.hypot(dx,dy); dx/=L; dy/=L
    X=((ax-cx)*dx+(ay-cy)*dy)/p; Y=((ay-cy)*dx-(ax-cx)*dy)/q
    ph=mp.atan2(Y,X)                       # nearest phase by Newton on the distance
    g=lambda E:(p*mp.cos(E)-X*p)*(-p*mp.sin(E))+(q*mp.sin(E)-Y*q)*q*mp.cos(E)
    ph=mp.findroot(g,ph)
    at=lambda E:(cx+p*mp.cos(E)*dx-q*mp.sin(E)*dy, cy+p*mp.cos(E)*dy+q*mp.sin(E)*dx)
    s0=at(ph); sh=(ax-s0[0],ay-s0[1])
    P=lambda s:(at(ph+W*s)[0]+sh[0],at(ph+W*s)[1]+sh[1])
    A=[mp.mpf(x) for x in segs[o][1][:2]]; B=[mp.mpf(x) for x in segs[(o+1)%N][1][:2]]
    D=(B[0]-A[0],B[1]-A[1]); DL=mp.hypot(*D)
    h=lambda s:((P(s)[1]-A[1])*D[0]-(P(s)[0]-A[0])*D[1])/DL
    end=1 if o==(e+1)%N else 0
    corner=segs[(e+1)%N][1][:2] if end else segs[e][1][:2]
    # walk back from the corner's end of the arc
    ks=[mp.mpf(10)**(-mp.mpf(j)/4) for j in range(60,0,-1)]
    prev=h(mp.mpf(end)); root=None
    for k in ks:
        s=1-k if end else k
        if h(s)*prev<0:
            lo=[x for x in ks if x<k][-1:] or [0]; lo=1-lo[0] if end else lo[0]
            root=mp.findroot(h,(lo,s),solver='anderson',tol=1e-60); break
    q_=P(root); u=((q_[0]-A[0])*D[0]+(q_[1]-A[1])*D[1])/DL**2
    d=mp.hypot(q_[0]-mp.mpf(corner[0]),q_[1]-mp.mpf(corner[1]))
    s2=root-(1-root)*9 if end else root*10
    print(t,f,i,'crossing at arc',mp.nstr(root,12),'line',mp.nstr(u,6),'d/eps',mp.nstr(d/eps,8),'judge',w[0][0]/float(eps),'| at corner',mp.nstr(prev/eps,4),'ten times as far',mp.nstr(h(s2)/eps,5),'segs',N)
