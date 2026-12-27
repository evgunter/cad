"""the printed edge's middle against the section (Newton on both surfaces from it), and the print's worst"""
from mut import *
for a in sys.argv[1:]:
    p,e=a.split(":"); e=int(e); f=F(p); u=eps(f); S=[f.surf(s) for _,s in f.adj()[e]]; c,s,t,_=span(f,e); X=cev(c,np.linspace(s,t,2001))[0]
    d=np.array([sdist(q,X) for q in S])/u; Y=X.copy()
    G=[grad(q,X) for q in S]
    def signed(q,g,Z):
        h=1e-3*0+1e-5; return (sdist(q,Z+h*g)**2-sdist(q,Z-h*g)**2)/(4*h)
    for _ in range(3):
        r=np.array([signed(q,g,Y) for q,g in zip(S,G)]).T
        for i in range(len(Y)):
            A=np.array([G[0][i],G[1][i]]); Y[i]-=np.linalg.pinv(A)@r[i]
    w=np.linalg.norm(Y-X,axis=1)/u; m=1000
    print(p,e,"u",u,"| middle: off surfaces",d[:,m].round(3),"off section %.3f"%w[m],"| worst: off surfaces",d.max(1).round(3),"off section %.3f"%w.max(), "| section residual %.1e"%max(sdist(q,Y).max()/u for q in S))
