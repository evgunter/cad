import math
from mpmath import mp, mpf
mp.prec = 400
EPS=1e-9
class F:  # f64 lane
    sqrt=staticmethod(math.sqrt); c=staticmethod(float)
class M:  # reference lane on the same written f64 numbers
    sqrt=staticmethod(mp.sqrt); c=staticmethod(mpf)
def run(L, steps, keep):
    pen=None; h=None
    for s in steps:
        k=s[0]
        if k=='at': pen=(L.c(s[1]),L.c(s[2]))
        elif k=='toward':
            dx,dy=L.c(s[1]),L.c(s[2]); n=L.sqrt(dx*dx+dy*dy); h=(dx/n,dy/n)
        elif k=='line':
            l=L.c(s[1]); pen=(pen[0]+l*h[0],pen[1]+l*h[1])
        elif k=='at_y':
            y=L.c(s[1]); l=(y-pen[1])/h[1]
            pen=(pen[0]+l*h[0], y if keep else pen[1]+l*h[1])
    return pen
def off(steps):
    ref=run(M,steps,True)
    return [float((mpf(run(F,steps,k)[0])-ref[0]))/EPS for k in (False,True)]
def spike(up,slope,runl=1.0):
    y1=1e-3; rise=slope*runl
    return [('at',0,0),('toward',.6,.8),('line',up),('toward',.3,-1.0),('at_y',y1),('toward',1.0,slope),('at_y',y1+rise)]
print("spike: worst |off|/eps  [lowered to a length, end keeps written y]")
for slope in (1e-4,1e-5,1e-6,5e-7):
    w=[0,0]
    for sc in (10,100,900):
        for k in range(12):
            o=off(spike(sc*(1+0.0137*k),slope)); w=[max(w[i],abs(o[i])) for i in (0,1)]
    print(f"  slope {slope:g}: {w[0]:.3g}  {w[1]:.3g}")
def fall(x0,y0,runl,f): return [('at',x0,y0),('toward',f,1.0),('at_y',y0+runl/f)]
print("falls from a written pen:")
for nm,a in [("canal 1:5000/900m",(0,0,900,5e3)),("1:10000/500m",(0,0,500,1e4)),("1:5000/100m at 600",(0,600,100,5e3)),("0.1m rising 10um",(0,0,.1,1e4)),("1m rising 10um",(0,0,1,1e5)),("1m at 1e-6, y0=600",(0,600,1,1e6))]:
    print("  ",nm,["%.3g"%v for v in off(fall(*a))])
print("pen genuinely computed across the line (up .6,.8 x L, down .6,-.8 x L, then slope s over 1 m):")
for Lg,s in [(900,1e-6),(900,2e-4),(900,1e-5),(1,1e-6),(1,1e-8),(100,2e-4)]:
    w=[0,0]
    for k in range(40):
        L1=Lg*(1+0.0137*k)
        st=[('at',0,0),('toward',.6,.8),('line',L1),('toward',.6,-.8),('line',L1),('toward',1.0,s),('at_y',s*1.0)]
        o=off(st); w=[max(w[i],abs(o[i])) for i in (0,1)]
    print(f"   L={Lg} slope={s:g}: {w[0]:.3g} {w[1]:.3g}")
print("pen computed by two written lengths (no written y), then slope s to at_y, ~1 m leg: |off|/eps, and gap/eps")
for Lg,s in [(900,1e-6),(900,1e-5),(900,2e-4),(100,2e-4),(100,1e-5),(10,1e-6),(1,1e-6),(1,1e-8)]:
    w=0
    for k in range(60):
        L1=Lg*(1+0.0137*k)
        len2=(0.8*L1-(1e-3-s))*math.sqrt(1.09)
        st=[('at',0,0),('toward',.6,.8),('line',L1),('toward',.3,-1.0),('line',len2),('toward',1.0,s),('at_y',1e-3)]
        ref=run(M,st,True); got=run(F,st,True)
        # only count legs whose true length is near 1 m
        w=max(w,abs(float(mpf(got[0])-ref[0]))/EPS)
    print(f"   L={Lg} slope={s:g}: {w:.3g}   (u*L/s/eps = {1.1e-16*Lg/s/EPS:.3g})")
