import random, math
exec(open('trav.py').read().split("for n,leg,slope,run in")[0])
def trav2(n, leg, slope, run, seed, off):
    r=random.Random(seed)
    legs=[(r.uniform(0,2*math.pi), leg*r.uniform(0.5,1.5)) for _ in range(n)]
    x0,y0=off+r.uniform(-5,5),off+r.uniform(-5,5)
    out=[]
    for lane in 'fmi':
        if lane=='f': c=float; cs=lambda t:(math.cos(t),math.sin(t))
        if lane=='m': c=mpf; cs=lambda t:(mp.cos(mpf(t)),mp.sin(mpf(t)))
        if lane=='i': c=I; cs=lambda t:(I(dn(math.cos(t)),up(math.cos(t))),I(dn(math.sin(t)),up(math.sin(t))))
        px,py=c(x0),c(y0)
        for th,l in legs:
            cx,sy=cs(th); px=px+cx*c(l); py=py+sy*c(l)
        out.append((px,py))
    ty=out[0][1]+slope*run; res=[]
    for lane,(px,py) in zip('fmi',out):
        c={'f':float,'m':mpf,'i':I}[lane]; sq={'f':math.sqrt,'m':mp.sqrt,'i':isqrt}[lane]
        dx,dy=c(1.0),c(slope); nn=sq(dx*dx+dy*dy); hx,hy=dx/nn,dy/nn
        res.append(px+((c(ty)-py)/hy)*hx)
    f,m,i=res
    return abs(float(mpf(f)-m))/EPS, max(i.hi-f,f-i.lo)/EPS
print("n legs, leg m, offset from origin m, slope: true max | encl med/max | refused/100 | model n*2ulp(off)/slope")
for n,leg,off,slope in [(20,5,0,2e-4),(20,5,300,2e-4),(20,5,600,2e-4),(20,5,900,2e-4),(8,5,600,1e-4),(20,5,600,1e-4),(20,5,200,1e-4),(20,5,900,5e-3),(100,5,900,5e-3),(20,5,600,1e-3),(5,5,900,2e-4),(3,5,900,1e-4)]:
    R=[trav2(n,leg,slope,60,s,off) for s in range(100)]
    te=max(a for a,_ in R); en=sorted(b for _,b in R)
    ulp=math.ulp(max(off,5*n/2))
    print(f"{n:3d} {leg:3d} {off:4d} {slope:.0e}: {te:.2g} | {en[50]:.3g}/{en[-1]:.3g} | {sum(e>9 for e in en)} | {n*2*ulp/slope/EPS:.3g}")
