"""The error of `rule.rs`'s own rule, at 45 digits with no rounding: the panels
are chosen as the code chooses them (f64), the eight nodes summed in mpmath,
and held to the oracle's integral, for the form and for its rate in each of
the circle's lean, its distance, the ratio and the two ends.
usage: rule_error.py SEED COUNT"""
import sys,random,math
from oracle import *
OCT=gauss(8)
def omega_form(k,M,n,u,v,d,r):
    def w(t):
        c,z=cos(t),sin(t)
        y=add(mul(n,d),mul(u,r*c),mul(v,r*z)); dy=add(mul(v,r*c),mul(u,-r*z))
        h=y[2]; g=y[0]*y[0]+y[1]*y[1]
        return (W(k,h)-M*h)/g*(y[0]*dy[1]-y[1]*dy[0])
    return w
def circle(L,d):
    n=(sin(L),mpf(0),cos(L)); u=(mpf(0),mpf(1),mpf(0)); return n,u,cross(n,u),d,sqrt(1-d*d)
def panels(k,L,d,t0,t1,CLEAR=8.0,LONGEST=math.pi/8):
    r=math.sqrt(max(0,1-d*d)); at=d*math.cos(L); cs=0.0; sn=r*float(cross((math.sin(L),0,math.cos(L)),(0,1,0))[2])
    bend=(k-1)*(k+1); pole=k/math.sqrt(abs(bend)) if bend else math.inf
    reach,top=math.hypot(cs,sn),math.atan2(sn,cs); B=[]
    for sign in(1,-1):
        if reach==0 or bend==0: continue
        re,im=((sign*pole-at)/reach,0) if bend>0 else (-at/reach,pole/reach)
        far,near=math.hypot(re+1,im),math.hypot(re-1,im)
        x=math.acos(max(-1,min(1,.5*(far-near)))); y=math.acosh(max(1,.5*(far+near)))
        B+=[(top+x,y),(top-x,y)]
    def clear(x,h):
        if not h<=LONGEST: return False
        for re,im in B:
            o=(x-re); o-=2*math.pi*round(o/(2*math.pi))
            if math.hypot(o,im)<CLEAR*h: return False
        return True
    st=[(0,0)]; out=[]
    while st:
        i,dep=st.pop(); n=1<<dep; step=(t1-t0)/n
        if dep<48 and not clear(t0+step*(i+.5),.5*abs(step)): st+=[(2*i+1,dep+1),(2*i,dep+1)]
        else: out.append((i,n))
    return out
def rule(P,x):
    k,L,d,t0,t1=x; w=omega_form(k,W(k,mpf(1)),*circle(L,d)); tot=mpf(0)
    for i,n in P:
        a,b=t0+(t1-t0)*i/n,t0+(t1-t0)*(i+1)/n; h=(b-a)/2; m=(a+b)/2
        tot+=h*sum(c*w(m+h*z) for z,c in OCT)
    return tot
def exact(x):
    k,L,d,t0,t1=x; return integrate(omega_form(k,W(k,mpf(1)),*circle(L,d)),t0,t1)
if __name__=='__main__':
    R=random.Random(int(sys.argv[1])); H=mpf(10)**-11; worst={}; most=0
    for c in range(int(sys.argv[2])):
        k=10**R.uniform(-3,3) if c%4 else 1+R.choice([-1,1])*10**R.uniform(-6,-.5)
        L=R.choice([R.uniform(0,math.pi/2),math.pi/2,10**R.uniform(-4,-1),math.pi/2-10**R.uniform(-5,-1)])
        d=R.choice([0.0,R.uniform(-.95,.95),min(.999999,math.cos(L+10**R.uniform(-5,-1)))])
        t0=R.uniform(-3,3); t1=t0+R.choice([2*math.pi,R.uniform(.01,6)])
        P=panels(k,L,d,t0,t1); most=max(most,len(P)); x=[mpf(z) for z in(k,L,d,t0,t1)]
        e0=exact(x); scale=max(k,1)*(t1-t0)*max(1e-3,1-d*d)**.5
        res=[abs(rule(P,x)-e0)/scale]
        for j in range(5):
            u=list(x); v=list(x); h=H*(x[0] if j==0 else 1); u[j]+=h; v[j]-=h
            ex=(exact(u)-exact(v))/(2*h); ru=(rule(P,u)-rule(P,v))/(2*h)
            res.append(abs(ru-ex)/max(abs(ex),scale))
            rel=abs(ru-ex)/max(abs(ex),mpf(10)**-25) ; worst[f'rel{j}']=max(worst.get(f'rel{j}',(0,)),(float(rel),(k,L,d,t0,t1,float(ex))))
        for j,z in enumerate(res): worst[j]=max(worst.get(j,(0,)),(float(z),(k,L,d,t0,t1,len(P))))
    for j,nm in enumerate(['value','d ratio','d lean','d dist','d t0','d t1']): print(nm,worst[j])
    for j in range(5): print('relative to the rate itself',j,worst[f'rel{j}'])
    print('most panels',most)
