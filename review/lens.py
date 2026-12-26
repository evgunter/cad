"""Two spans between the same two vertices: how wide apart they get, and where they cross."""
import sys,collections; from oracle import *
V=np.linspace(L(0),L(1),2001)
t=collections.Counter(); worst=[]
for path in sys.argv[1:]:
    for line in open(path):
        p=line.strip().split(','); eps=float(p[1]); host,leg=p[6:14],p[14:22]; said=[s for s in p[22:] if s!='-']
        x,y=curve(leg,V,True); h,on=height(host,x,y); h=np.where(on,h,0).astype(float)/eps
        far=np.minimum(np.hypot(x-x[0],y-y[0]),np.hypot(x-x[-1],y-y[-1])).astype(float)/eps
        up,down=h.max(),-h.min(); wide=max(up,down); both=min(up,down)
        inner=np.nonzero((h[1:]*h[:-1]<0)&(far[1:]>20))[0]
        noise=max(8*2.3e-16*max(size(host),size(leg),1)/eps,1e-6)
        what='crosses inside' if len(inner) and both>noise else 'no wider than eps' if wide<=1 else 'in the gap' if wide<=10 else 'wide'
        for s in set(said): t[(host[0]+leg[0],what,s)]+=1
        if any(s.startswith('excused') for s in said) and what in('crosses inside','no wider than eps'): worst.append((what,both,wide,said,line.strip()))
for k in sorted(t): print(k,t[k])
print(len(worst)); worst.sort(key=lambda w:-w[1])
for w in worst[:5]: print(w)
