# cusps DRAWN tangent (sound), at the origin and far off: what the instance and seg say
from geo import *
R=random.Random(3); cases=[];tag=[]
for i in range(6000):
    eps=R.choice([1e-9,1.37e-12]); f=R.choice([0,100.,700.]); V=(f+R.uniform(-1,1),.6*f+R.uniform(-1,1)); h=R.uniform(0,6)
    r=lu(R,.05,3); r2=r*(1+R.choice([1,-1])*lu(R,1e-7,.5))
    def leg(r):
        c=(V[0]-r*math.sin(h),V[1]+r*math.cos(h)); w=(V[0]-c[0],V[1]-c[1]); s=min(R.uniform(.3,1)/r,3)
        return arc(V,(c[0]+w[0]*math.cos(s)-w[1]*math.sin(s),c[1]+w[0]*math.sin(s)+w[1]*math.cos(s)),c,r,s)
    a=leg(r); a=('A',a[3],a[4],a[1],a[2],a[5],a[6],a[7],-a[8]); cases.append((eps,10.0,'10',a,leg(r2))); tag.append((eps,f))
o=ask(cases); open(S+'/c7','w').write('\n'.join(f"{c[0]!r} {text(c[3])} {text(c[4])}" for c in cases))
open(S+'/c7.how','w').write('\n'.join(f"{t[0]:g} {t[1]:g} {'excused' if excused(x,'10') else {'R':'refuse','S':'run','P':'named'}[x[0]]}" for t,x in zip(tag,o)))
