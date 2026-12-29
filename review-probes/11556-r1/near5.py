# a puck by a plate's notch: the wall leaves the flat at angle a0 (deg) and turns to a1 over chord c; the notch's edge at g
# off the flat's rim.  Oracle: least distance of the plate's edge to the wall, sampled finely.  Any touch must be said.
from lib import *
import random
def wallpts(a0,a1,c):
    # arc: chord length c, tangent a0 at start, a1 at end -> chord direction mid, bulge tan((a1-a0)/4)
    mid=(a0+a1)/2; return (1+c*math.cos(mid),c*math.sin(mid)),math.tan((a1-a0)/4)
def puck(doc,a0,a1,c):
    (x,z),b=wallpts(a0,a1,c)
    return rev(doc,loop([(0,0),(1,0,b),(x,z),(x,z+.5),(0,z+.5)]))
def scene(a0,a1,c,g,dz):
    def f(doc):
        n=ext(doc,1,loop([(-2,-2),(3,-2),(3,2),(g,2),(g,-.8),(-2,-.8)]))
        return [(n,ID),(puck(doc,a0,a1,c),fmul(turnframe((0,0,1),.6,(-1,0,1+dz)),UP))]
    return f
def dist(a0,a1,c,g,dz):
    # height of wall over plane at arc-length s from rim: exact; region of plate x>=g,z<=0; returns signed least gap
    k=(a1-a0)/ (c*((a1-a0)/2)/math.sin((a1-a0)/2)) if abs(a1-a0)>1e-12 else 0.
    Ltot=(a1-a0)/k if k else c
    def pt(s):
        if not k: return s*math.cos(a0),s*math.sin(a0)
        h=k*s/2; ch=2*math.sin(h)/k; return ch*math.cos(a0+h),ch*math.sin(a0+h)
    best=1e9
    S=[0]+[Ltot*10**(-13+13*i/6000) for i in range(6001)]
    if g<=0: best=min(best,dz)
    # tangent stationary point where slope 0
    for s in S:
        x,z=pt(s); z+=dz
        d=z if x>=g else math.hypot(g-x,max(z,0)) 
        best=min(best,d)
    return best
if __name__=='__main__':
    seed,secs=int(sys.argv[1]),float(sys.argv[2]); r=random.Random(seed); t0=__import__("time").time()
    import time,collections; c=collections.Counter(); i=0
    crit=math.degrees(math.asin(4/9))
    while time.time()-t0<secs:
        i+=1
        a0=math.radians(r.choice([0,1e-3,.1,5,crit-.1,crit+.1,crit+.5,30,45,r.uniform(0,80)]))
        a1=a0+math.radians(r.choice([0,20,-20,60,-60,r.uniform(-70,70)]))
        if a1<-a0: a1=-a0*.9
        a1=min(a1,math.radians(88))
        if (a0+a1)/2<math.radians(.05): a1=a0+math.radians(60)
        ch=r.choice([.5,.1,.02])
        # g so that the wall is t eps over the plane there, or log-uniform
        tt=r.choice([.1,.5,.9,1.5,3,8,30]); dz=r.choice([0,.5,-.5])*EPS
        sl=math.sin(a0)
        if r.random()<.7:
            kk=(a1-a0)/ch
            if kk>0: g=(-math.tan(a0)+math.sqrt(math.tan(a0)**2+2*kk*tt*EPS))/kk
            elif a0>0: g=tt*EPS/math.tan(a0)
            else: g=1e-4
        else: g=10**r.uniform(math.log10(EPS)-1,-2)
        turned=r.random()<.5
        s,x,n=check(scene(a0,a1,ch,g,dz),turned)
        d=dist(a0,a1,ch,g,dz)
        k='touch' if d<=EPS else 'band' if d<=10*EPS else 'clear'
        c[k,'steep' if a0>math.radians(crit) else 'level',s]+=1
        if s=='QUIET' and k!='clear' : print('!!' if k=='touch' else '??',k,s,n,'a0 %.4f a1 %.2f c %g g %.3e dz %.1f eps d %.3f eps turned %d'%(math.degrees(a0),math.degrees(a1),ch,g,dz/EPS,d/EPS,turned),flush=True)
        if s=='REFUSED': print(x[0][:200],flush=True)
    print(seed,EPS,i); [print('  ',v,k) for k,v in sorted(c.items())]
