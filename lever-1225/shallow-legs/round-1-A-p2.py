import math
from fractions import Fraction as F
from decimal import Decimal,getcontext
import mpmath as mp
mp.mp.dps=60
U=2.0**-53
nx=math.nextafter; INF=math.inf
class I:
    def __init__(s,a,b=None): s.a=a; s.b=a if b is None else b
    @staticmethod
    def out(lo,hi):  # exact Fractions -> outward
        a=float(lo); a=nx(a,-INF)
        b=float(hi); b=nx(b,INF)
        return I(a,b)
    def __add__(s,o): return I.out(F(s.a)+F(o.a),F(s.b)+F(o.b))
    def __sub__(s,o): return I.out(F(s.a)-F(o.b),F(s.b)-F(o.a))
    def __mul__(s,o):
        p=[F(x)*F(y) for x in(s.a,s.b) for y in(o.a,o.b)]; return I.out(min(p),max(p))
    def __truediv__(s,o):
        assert o.a>0 or o.b<0
        p=[F(x)/F(y) for x in(s.a,s.b) for y in(o.a,o.b)]; return I.out(min(p),max(p))
    def sqrt(s): return I(nx(math.sqrt(s.a),-INF),nx(math.sqrt(s.b),INF))
    def w(s): return s.b-s.a
class Kf:
    lit=staticmethod(float); sqrt=staticmethod(math.sqrt)
class Ki:
    lit=staticmethod(lambda x:I(float(x))); sqrt=staticmethod(lambda x:x.sqrt())
class Km:
    lit=staticmethod(lambda x:mp.mpf(float(x))); sqrt=staticmethod(mp.sqrt)
def run(K,steps,verb):
    """verb: 0 = lowered to len; 1 = written coord kept, x by dx/dy ratio"""
    x=y=None;h=None
    for s in steps:
        if s[0]=='at': x,y=K.lit(s[1]),K.lit(s[2])
        elif s[0]=='to': 
            dx,dy=K.lit(s[1]),K.lit(s[2]); 
            n=K.sqrt(dx*dx+dy*dy); h=(dx/n,dy/n)
        elif s[0]=='line':
            l=K.lit(s[1]); x=x+h[0]*l; y=y+h[1]*l
        elif s[0]=='aty':
            t=K.lit(s[1]); g=(t-y)/h[1]
            if verb: x=x+h[0]*g; y=t
            else: x=x+h[0]*g; y=y+h[1]*g
    return x,y
eps=1e-9
def rep(name,steps):
    ex=run(Km,steps,1)[0]
    out=[]
    for v in(0,1):
        f=run(Kf,steps,v)[0]; i=run(Ki,steps,v)[0]
        far=max(abs(i.a-f),abs(i.b-f))
        out.append(f"err {float(mp.mpf(f)-ex)/eps:9.3g}e  encl {far/eps:9.3g}e")
    print(f"{name:44s}| len: {out[0]} | kept: {out[1]}")
rep("0.1 rising 10um",[('at',0,0),('to',1,1e-4),('aty',1e-5)])
rep("1 rising 10um",[('at',0,0),('to',1,1e-5),('aty',1e-5)])
rep("canal 1:5000 900 m typed",[('at',0,0),('to',5000,1),('aty',.18)])
rep("canal 1:5000 100m at 600",[('at',0,600),('to',5000,1),('aty',600.02)])
rep("canal 1:10000 500 at 600",[('at',0,600),('to',10000,1),('aty',600.05)])
def spike(up,sl,back):
    y1=1e-3
    b=('aty',y1) if back=='aty' else ('line',back)
    return [('at',0,0),('to',.6,.8),('line',up),('to',.3,-1.0),b,('to',1.0,sl),('aty',y1+sl)]
for sl in(1e-4,1e-6,5e-7): rep(f"spike 900 back aty, slope {sl}",spike(913.7,sl,'aty'))
for up in (30.,900.):
  for sl in(1e-3,2e-4,1e-4,1e-5,1e-6): rep(f"spike {up} back by LENGTH, slope {sl}",spike(up,sl,up*.8*math.sqrt(1.09)-1e-3+1e-5*0))
# chain of canal reaches at 1:5000, pen from lengths: 9 reaches of 100 m at varied falls, last to a height
st=[('at',0,600)]
for k in range(8): st+= [('to',5000+37*k,1),('line',100)]
rep("canal of 8 length reaches at 600, last aty",st+[('to',5000,1),('aty',600.18)])
st=[('at',0,600)]
for k in range(8): st+= [('to',10000+37*k,1),('line',100)]
rep("  same 1:10000",st+[('to',10000,1),('aty',600.09)])
rep("diag pen: line 900 @ .6,.8 then 1:5000",[('at',0,0),('to',.6,.8),('line',900),('to',5000,1),('aty',720.1)])
rep("diag pen: line 900 then 1:10000",[('at',0,0),('to',.6,.8),('line',900),('to',10000,1),('aty',720.1)])
rep("diag pen: line 900 then 1:1000",[('at',0,0),('to',.6,.8),('line',900),('to',1000,1),('aty',720.1)])
print("--- traced flat side y=600, plane read as (q-o).n/(d.n), through a frame n=(0,1), origin (-50,600)")
for sl in (2e-4,1e-4,1e-5,1e-6,1e-7):
    y0=600-sl
    def tr(K):
        ox,oy=K.lit(0.),K.lit(y0); dx,dy=K.lit(1.),K.lit(sl); n=K.sqrt(dx*dx+dy*dy); ux,uy=dx/n,dy/n
        # identity rigid motion applied to the pen (adds rounding only in the enclosure)
        z=K.lit(0.); o=K.lit(1.); ox,oy=ox*o+oy*z+z, ox*z+oy*o+z
        return ox+ux*((K.lit(600.)-oy)/uy)
    f=tr(Kf);i=tr(Ki);print(sl,"err",float(f-float(tr(Km)))/eps,"encl",max(abs(i.a-f),abs(i.b-f))/eps)
