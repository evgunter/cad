# f64 port of meet at a8d9a0b (Crossing, crossing_of, stated); curves as the code has them
import sys; sys.path.insert(0,'/root/.local/share/cad-work/review-12174-scratch')
from meet import math,random,D,sq
hyp=lambda x,y:math.sqrt(x*x+y*y)
rt=lambda x:math.sqrt(max(x,0.0))
def through(p,o):
    if p[0]=='L': _,n,c=p; return (n,0.0,c-n[0]*o[0]-n[1]*o[1])
    _,c,r=p; v=(o[0]-c[0],o[1]-c[1]); l=hyp(*v); return ((v[0]/l,v[1]/l),1/l,r-l)
def stated(p,at):
    g=[]
    for q in p:
        if q[0]=='L': k=q[1][0]*at[0]+q[1][1]*at[1]-q[2]; g.append((k*q[1][0],k*q[1][1]))
        else: g.append((0.0,0.0))
    return at[0]-(g[0][0]+g[1][0]),at[1]-(g[0][1]+g[1][1])
def cross_of(p,s,ag):
    a,b=p
    if a[0]=='L' and b[0]=='L':
        n,c=a[1:];m,q=b[1:]; m=(m[0]*ag,m[1]*ag);q=q*ag; su=(n[0]+m[0],n[1]+m[1]);L=hyp(*su);si=n[0]*m[1]-n[1]*m[0];u=(su[0]/L,su[1]/L)
        o,x=(c+q)/L,(q-c)*L/(2*si); return u[0]*o-u[1]*x,u[1]*o+u[0]*x
    if a[0]=='L':
        n,c=a[1:];e,r=b[1:]; o=c-(n[0]*e[0]+n[1]*e[1]); x=rt((r-o)*(r+o))*s; return e[0]+(n[0]*o-n[1]*x),e[1]+(n[1]*o+n[0]*x)
    if b[0]=='L': return cross_of((b,a),-s,ag)
    c,r=a[1:];e,q=b[1:]; bt=(e[0]-c[0],e[1]-c[1]);f=hyp(*bt);u=(bt[0]/f,bt[1]/f); al=(r-q)*(r+q)/(2*f)
    ac=rt((r+q-f)*(r+q+f)*((f+(r-q))*(f-(r-q))))*s/(2*f)
    return (c[0]+e[0])/2+(u[0]*al-u[1]*ac),(c[1]+e[1])/2+(u[1]*al+u[0]*ac)
def meet2(p,o):
    a,b=through(p[0],o),through(p[1],o); ag=1.0
    if a[0][0]*b[0][0]+a[0][1]*b[0][1]<0: b=((-b[0][0],-b[0][1]),-b[1],-b[2]); ag=-1.0
    su=(a[0][0]+b[0][0],a[0][1]+b[0][1]);L=hyp(*su);si=a[0][0]*b[0][1]-a[0][1]*b[0][0]
    S,Cc=si/L,L/2; bend,turn,P=a[1]+b[1],b[1]-a[1],a[1]*b[1]; w,e=a[2]+b[2],b[2]-a[2]; sc=(1+a[1]*a[2])*(1+b[1]*b[2])
    s2=S*S+e*(turn-P*e/2)/2; c2=Cc*Cc+w*(bend+P*w/2)/2; clear=2*rt(s2)*rt(c2)/sc
    cs=Cc+rt(c2); sh=w*w/(4*cs*cs-P*w*w); out=(w-2*bend*S*S*sh)/(2*Cc); al=-turn*S*sh; n=(su[0]/L,su[1]/L)
    car=(o[0]+(n[0]*out-n[1]*al),o[1]+(n[1]*out+n[0]*al))
    sens=ag if S>0 else -ag
    return (stated(p,cross_of(p,sens,ag)) if clear>0 else None),clear,stated(p,car),e
def refc(p,o):
    """60 digits: the crossing of the curves as stored, in the sense they had at the old corner."""
    q=[]
    for c in p:
        if c[0]=='L':
            n=(D(c[1][0]),D(c[1][1]));l=(n[0]**2+n[1]**2).sqrt(); q.append(('L',(n[0]/l,n[1]/l),D(c[2])/l))
        else: q.append(('C',(D(c[1][0]),D(c[1][1])),D(c[2])))
    nrm=lambda c,x:c[1] if c[0]=='L' else ((x[0]-c[1][0])/((x[0]-c[1][0])**2+(x[1]-c[1][1])**2).sqrt(),(x[1]-c[1][1])/((x[0]-c[1][0])**2+(x[1]-c[1][1])**2).sqrt())
    sg=lambda x:(lambda a,b:a[0]*b[1]-a[1]*b[0])(nrm(q[0],x),nrm(q[1],x))
    a,b=q
    if a[0]==b[0]=='L':
        d=a[1][0]*b[1][1]-a[1][1]*b[1][0]; return ((a[2]*b[1][1]-a[1][1]*b[2])/d,(a[1][0]*b[2]-a[2]*b[1][0])/d)
    if b[0]=='L': a,b=b,a
    if a[0]=='L': n=a[1];h=a[2]-(n[0]*b[1][0]+n[1]*b[1][1]);c,r=b[1],b[2]
    else:
        v=(b[1][0]-a[1][0],b[1][1]-a[1][1]);d=(v[0]**2+v[1]**2).sqrt();n=(v[0]/d,v[1]/d);h=(d*d+a[2]**2-b[2]**2)/(2*d);c,r=a[1],a[2]
    t=r*r-h*h
    if t<=0:return None
    t=t.sqrt(); so=sg((D(o[0]),D(o[1])))
    for s in(t,-t):
        x=(c[0]+n[0]*h-n[1]*s,c[1]+n[1]*h+n[0]*s)
        if sg(x)*so>0:return x
