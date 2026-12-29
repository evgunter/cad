# f64 port of meet/Crossing at 3fcf856, against a 60-digit reference that keeps the sense.
import math,random,sys
from decimal import Decimal as D, getcontext
getcontext().prec=60
sq=lambda x:x*x
def followed(t,v,d):
    m,k,dd=t; s=1+k*d
    return (((m[0]+k*v[0])/s,(m[1]+k*v[1])/s),k/s,dd-d)
class C:
    def __init__(s,at,a,b,half,clear): s.at,s.a,s.b,s.half,s.clear=at,a,b,half,clear
    def sine(s): return 2*s.half[0]*s.half[1]
    def spread(s): return math.sqrt(max(sq(s.b[1]-s.a[1])+4*s.a[1]*s.b[1]*sq(s.half[0]),0))
    def gap(s):
        q=s.spread()+abs(s.b[1]-s.a[1]); n=4*sq(s.half[0])
        return n/q if q else (math.inf if n else math.nan)
    def fol(s,v,dd,half,clear):
        p=(1+s.a[1]*dd[0])*(1+s.b[1]*dd[1]); sc=math.sqrt(p) if p>=0 else math.nan
        return C((s.at[0]+v[0],s.at[1]+v[1]),followed(s.a,v,dd[0]),followed(s.b,v,dd[1]),(half[0]/sc,half[1]/sc),min(s.clear,clear/sc))
    def alike(s,d):
        ma,ka,_=s.a; mb,kb,_=s.b; sin,cos=s.half
        prod=ka*kb; mean=(ka+kb)/2
        left=(1+ka*d)*(1+kb*d)-sq(sin); ca=math.sqrt(max(left,0)); su=cos+ca
        bend=(0.5+prod*sq(d)/(4*(cos*ca+sq(cos)+mean*d)))/sq(su)
        al=-2*sin*(kb-ka)*sq(d)*bend; out=d/cos*(1-4*sq(sin)*mean*d*bend)
        n=((ma[0]+mb[0])/(2*cos),(ma[1]+mb[1])/(2*cos))
        return s.fol((n[0]*out-n[1]*al,n[1]*out+n[0]*al),(d,d),(sin,ca),ca)
    def slid(s,sense):
        m,ka,_=s.a; _,kb,e=s.b; sc=1+kb*e
        q=sq(s.half[0])+e*(kb-ka)/2-ka*kb*sq(e)/4
        sin=math.sqrt(max(q,0))*sense; cos=math.sqrt(max(sc-q,0)); after=2*sin*cos
        ac=e+kb*sq(e)/2; su=s.sine()+after; den=sq(su)+sq(ka*ac)
        ov=2*ac/den if den else math.nan
        al,out=ov*su,-ov*ka*ac
        return s.fol((m[0]*out-m[1]*al,m[1]*out+m[0]*al),(0.0,e),(sin,cos),abs(after)/math.sqrt(sc))
    def sw(s): return C(s.at,s.b,s.a,(-s.half[0],s.half[1]),s.clear)
def start(at,a,b):
    su=(a[0][0]+b[0][0],a[0][1]+b[0][1]); L=math.hypot(*su); si=a[0][0]*b[0][1]-a[0][1]*b[0][0]
    return C(at,a,b,(si/L,L/2),1.0)
turn=lambda t:((-t[0][0],-t[0][1]),-t[1],-t[2])
def meet(at,a,b,flip=(0,0,0)):
    neg=(a[0][0]*b[0][0]+a[0][1]*b[0][1])<0
    if neg: b=turn(b)
    if (abs(a[2])-abs(b[2])>0)^bool(flip[1]): a,b=b,a
    com=a[2] if (abs(a[2]+b[2])-abs(a[2]-b[2])>0)^bool(flip[2]) else 0.0
    st=start(at,a,b); c=st.alike(com); sg=1.0 if st.sine()>0 else -1.0
    r=c.slid(sg).sw().slid(-sg)
    return r.at,r.clear,st
def ref(at,a,b):
    """Exact crossing of the moved curves whose sense is the old one's; None if they do not cross."""
    A=[(D(t[0][0]),D(t[0][1])) for t in (a,b)]
    # renormalise the normals exactly
    A=[(m[0]/(m[0]**2+m[1]**2).sqrt(),m[1]/(m[0]**2+m[1]**2).sqrt()) for m in A]
    K=[D(a[1]),D(b[1])]; d=[D(a[2]),D(b[2])]
    # curve i: k|x|^2/2 + m.x = d + k d^2/2   (x from the old corner)
    c=[d[i]+K[i]*d[i]**2/2 for i in (0,1)]
    # eliminate: radical line  (kb ma - ka mb).x = kb ca - ka cb ; for two lines use Cramer
    si=A[0][0]*A[1][1]-A[0][1]*A[1][0]
    if K[0]==0 and K[1]==0:
        return ((c[0]*A[1][1]-A[0][1]*c[1])/si,(A[0][0]*c[1]-c[0]*A[1][0])/si)
    L=(K[1]*A[0][0]-K[0]*A[1][0],K[1]*A[0][1]-K[0]*A[1][1]); R=K[1]*c[0]-K[0]*c[1]
    n=L[0]**2+L[1]**2
    if n==0: return None
    i=0 if K[0]!=0 else 1
    m,k,cc=A[i],K[i],c[i]
    f=(L[0]*R/n,L[1]*R/n); u=(-L[1],L[0])
    # k/2|f+s u|^2+m.(f+s u)=cc
    qa=k*n/2; qb=m[0]*u[0]+m[1]*u[1]; qc=k*(f[0]**2+f[1]**2)/2+m[0]*f[0]+m[1]*f[1]-cc
    dis=qb*qb-4*qa*qc
    if dis<=0: return None
    for s in ((-qb+dis.sqrt())/(2*qa),(-qb-dis.sqrt())/(2*qa)):
        x=(f[0]+s*u[0],f[1]+s*u[1])
        g=[((A[j][0]+K[j]*x[0])/(1+K[j]*d[j]),(A[j][1]+K[j]*x[1])/(1+K[j]*d[j])) for j in (0,1)]
        if (g[0][0]*g[1][1]-g[0][1]*g[1][0])*si>0: return x
def err(r,x,at): return math.hypot(float(D(r[0])-D(at[0])-x[0]),float(D(r[1])-D(at[1])-x[1]))
