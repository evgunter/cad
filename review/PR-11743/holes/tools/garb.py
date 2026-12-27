import sys; A=sys.argv[1:]
from split import *
P=[]
for p in A:
    f0=F(p); e=[e for e in wall_edges(f0) if span(f0,e)[3]][0]; c,lo,hi,_=span(f0,e)
    for q in (.04,.4):
      for h in (1e-6,1e-3):
        f=F(p); e2=split(f,e,cev(c,lo+q*(hi-lo))[0][0]); x=np.linspace(0,1,400); X=cev(c,lo+q*x*(hi-lo))[0]
        X=X+h*np.sin(np.pi*x)[:,None]*np.array([.3,.5,.8]); putcurve(f,e,fitc(X)); P.append(save(f,f"{out}/garb-{q}-{h}.step"))
for r in read(P): print(r[:330])
