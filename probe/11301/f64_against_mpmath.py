import sys
from mpmath import mp,mpf,atan2,pi
mp.dps=50
names=["head","main","sqrt(1+t^2)"]
for f in sys.argv[1:]:
    reg={}
    n=0
    for l in open(f):
        if not l.startswith("F "): continue
        ax,ay,ux,uy,bx,by,*sw=[float(x) for x in l.split()[1:]]
        dx,dy=mpf(bx)-mpf(ax),mpf(by)-mpf(ay)
        ux,uy=mpf(ux),mpf(uy)
        al=ux*dx+uy*dy; ac=ux*dy-uy*dx
        t=2*atan2(ac,al)          # in (-2pi,2pi), the sense's sign
        key="ahead" if al>=0 else "behind"
        d=max(abs(ax),abs(ay))/float((dx*dx+dy*dy)**.5)
        key+=" near" if d<1 else " far"
        r=reg.setdefault(key,[[],0,0,0])
        e=[float(abs((mpf(s)-t)/t)*2**53) for s in sw]
        r[0].append(e); n+=1
        r[1]+=e[0]<e[1]; r[2]+=e[1]<e[0]
        assert all((s>0)==(t>0) for s in sw)
    print(f,n)
    for k,r in sorted(reg.items()):
        print(" ",k,len(r[0]),"head nearer",r[1],"main nearer",r[2])
        for i,nm in enumerate(names):
            c=sorted(x[i] for x in r[0]); print("     %-12s mean %.3f p99 %.3f max %.3g"%(nm,sum(c)/len(c),c[int(.99*len(c))],c[-1]))
        print("     worst |head|-|main| %.3f, worst |main|-|head| %.3f"%(max(x[0]-x[1] for x in r[0]),max(x[1]-x[0] for x in r[0])))
