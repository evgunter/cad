import numpy as np, sys, re
R,r=0.6,0.5; vlo,vhi=np.pi-0.4,np.pi+0.4
def nrm(th,v): return np.array([np.cos(v)*np.cos(th), np.sin(v), -np.cos(v)*np.sin(th)])
def dth(th): return np.array([-np.sin(th),0,-np.cos(th)])
def dv(th,v): return np.array([-np.sin(v)*np.cos(th), np.cos(v), np.sin(v)*np.sin(th)])
def run(e,th0,v0,h):
    tot=0
    for d in (1,-1):
        th,v=th0,v0; prev=None
        for _ in range(100000):
            n=nrm(th,v); s=n.dot(e); t=e-n*s; tl=np.linalg.norm(t)
            if s<=0 or tl<1e-9: break
            if prev is not None and prev.dot(t)<=0: break
            prev=t
            thm=th+d*0.5*h*t.dot(dth(th))/tl/(R+r*np.cos(v)); vm=v+d*0.5*h*t.dot(dv(th,v))/tl/r
            n=nrm(thm,vm); sm=n.dot(e); tm=e-n*sm; tml=np.linalg.norm(tm)
            if sm<=0 or tml<1e-9: break
            if not (0<=thm<=2 and vlo<=vm<=vhi): break
            th+=d*h*tm.dot(dth(thm))/tml/(R+r*np.cos(vm)); v+=d*h*tm.dot(dv(thm,vm))/tml/r
            tot+=sm*h
    return tot
def truth(e):
    best=0
    for th in np.linspace(0.01,1.99,14):
        for v in np.linspace(vlo+0.005,vhi-0.005,9):
            best=max(best,run(e,th,v,1e-3))
    return best
seen={}
for line in open(sys.argv[1]):
    m=re.match(r'(\S+) M(\d) with:\s+below: (\S+), above: (\S+) , against:\s+below: (\S+), above: (\S+)',line)
    if not m: continue
    p=np.array([float(x) for x in m.group(1).split(',')]); p/=np.linalg.norm(p)
    if m.group(1) not in seen: seen[m.group(1)]=(truth(p),truth(-p))
    tw,ta=seen[m.group(1)]
    bw,aw,ba,aa=[float(m.group(i)) for i in (3,4,5,6)]
    flag=""
    if aw<tw*0.99-1e-4: flag+=" ABOVE-UNDER(with)"
    if aa<ta*0.99-1e-4: flag+=" ABOVE-UNDER(against)"
    if bw>tw*1.01+1e-4: flag+=" BELOW-OVER(with)"
    if ba>ta*1.01+1e-4: flag+=" BELOW-OVER(against)"
    print(f"{m.group(1)} M{m.group(2)} with: below {bw:.5f} truth {tw:.5f} above {aw:.5f} | against: below {ba:.5f} truth {ta:.5f} above {aa:.5f}{flag}")
