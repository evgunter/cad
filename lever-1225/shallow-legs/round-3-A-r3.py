import random,math,mpmath as mp
from fractions import Fraction as F
mp.mp.dps=50
U=math.ulp; INF=math.inf; nx=math.nextafter
# interval: tight (exact ops stay exact) or loose (always one float outward)
class I:
    loose=False
    def __init__(s,a,b=None): s.a=a;s.b=a if b is None else b
def out(lo,hi):
    a,b=float(lo),float(hi)
    if I.loose: return I(nx(a,-INF),nx(b,INF))
    return I(a if F(a)<=lo else nx(a,-INF), b if F(b)>=hi else nx(b,INF))
def add(x,y): return out(F(x.a)+F(y.a),F(x.b)+F(y.b))
def sub(x,y): return out(F(x.a)-F(y.b),F(x.b)-F(y.a))
def mul(x,y):
    p=[F(u)*F(v) for u in(x.a,x.b) for v in(y.a,y.b)];return out(min(p),max(p))
def div(x,y):
    p=[F(u)/F(v) for u in(x.a,x.b) for v in(y.a,y.b)];return out(min(p),max(p))
def trig(f,x):
    m=(mp.mpf(x.a)+mp.mpf(x.b))/2;h=(mp.mpf(x.b)-mp.mpf(x.a))/2;v=getattr(mp,f)(m)
    lo,hi=float(v-h),float(v+h);return I(nx(lo,-INF),nx(hi,INF))
eps=1e-9
def run(y0,legs,tgt,fall,summed,rel):
    # legs: (delta,len) with heading = sum of deltas (summed) or bearing given directly
    A=I(0.);x=I(-900.);y=I(0.) if rel else I(y0);fx,fy=-900.,(0. if rel else y0);fa=0.;ta=mp.mpf(0);tx=mp.mpf(-900);ty=mp.mpf(y0)
    for d,l in legs:
        if summed: A=add(A,I(d));fa+=d;ta+=mp.mpf(d)
        else: A=I(d);fa=d;ta=mp.mpf(d)
        x=add(x,mul(trig('cos',A),I(l)));y=add(y,mul(trig('sin',A),I(l)))
        fx+=math.cos(fa)*l;fy+=math.sin(fa)*l;tx+=mp.cos(ta)*l;ty+=mp.sin(ta)*l
    n=math.hypot(fall,1);hx,hy=fall/n,-1/n
    r=lambda v:I(nx(v,-INF),nx(v,INF))
    if rel: g=sub(sub(I(tgt),I(y0)),y);fg=(tgt-y0)-fy
    else: g=sub(I(tgt),y);fg=tgt-fy
    X=add(x,mul(r(hx),div(g,r(hy))));f=fx+hx*(fg/hy);t=tx+(ty-mp.mpf(tgt))*fall
    return float(abs(mp.mpf(f)-t))/eps, max(X.b-f,f-X.a)/eps
def table(name,y0,n,L,sp,fall,defl,N=60,last=60):
    row=[]
    for loose in(True,False):
      for rel in(False,True):
        random.seed(3);I.loose=loose;es=[];ws=[]
        for _ in range(N):
            legs=[];p=0.;y=y0
            for k in range(n):
                b=math.radians(round(random.uniform(-sp,sp) if sp>1 else -random.uniform(0,sp),5));l=round(random.uniform(*L),3)
                legs.append((b-p if defl else b,l));p=b;y+=l*math.sin(b)
            e,w=run(y0,legs,round(y-last/fall,3) if abs(round(y-last/fall,3)-y)>1e-4 else round(y-last/fall,3)-.01,fall,defl,rel);es.append(e);ws.append(w)
        ws.sort();row.append(f"{'loose' if loose else 'tight'}/{'offset' if rel else 'abs'}: err {max(es):.2g} encl {ws[N//2]:.3g}/{ws[-1]:.3g} ref {sum(w>9 for w in ws)}/{N}")
    print(name,'\n   ','\n    '.join(row),flush=True)
table('canal 8x100 lengths 1:10000 y=600',600,8,(90,110),.012,10000,0)
table('deflect summed 20x60 1:5000 y=500',500,20,(40,80),45,5000,1)
table('deflect summed 20x60 1:5000 y=0',0,20,(40,80),45,5000,1)
table('deflect summed 20x45 1:5000 y=0',0,20,(40,50),45,5000,1)
table('bearing 20x60 1:5000 y=500',500,20,(40,80),45,5000,0)
table('bearing 20x60 1:10000 y=500',500,20,(40,80),45,10000,0)
table('bearing 20x100 1:5000 y=0',0,20,(90,110),45,5000,0)
table('bearing 20x100 1:10000 y=0',0,20,(90,110),45,10000,0)
table('deflect summed 20x100 1:5000 y=0',0,20,(90,110),45,5000,1)
table('deflect summed 20x100 1:1000 y=0',0,20,(90,110),45,1000,1)
