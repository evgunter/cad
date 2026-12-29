# carried: two curves moved ALIKE (after normals agree) against the exact crossing, any angle; and near a touch
from meet2 import *
random.seed(77); w=(0,);n=0
for _ in range(150000):
    o=(random.uniform(.5,3),random.uniform(-1,1)); h=random.uniform(0,6.283); t=random.choice([1,-1])*(10**random.uniform(-7,0.19))
    d=random.uniform(-.9,.9)*random.choice([1,.1,.01]); q=[]
    for f in(h,h+t):
        nn=(math.cos(f),math.sin(f)); kd=random.choice('LCc')
        if kd=='L': q.append(('L',nn,nn[0]*o[0]+nn[1]*o[1]+d))
        else: r=10**random.uniform(-1,1.5);s=1 if kd=='C' else -1; q.append(('C',(o[0]-s*nn[0]*r,o[1]-s*nn[1]*r),r+s*d))
    if any(c[0]=='C' and c[2]<.02 for c in q) or abs(t)>1.57: continue
    if q[0][0]==q[1][0]=='L' and abs(t)<1e-4: continue
    x=refc(q,o)
    if x is None or abs(t)<1e-3: continue
    at,cl,car,e=meet2(q,o); n+=1
    er=math.hypot(float(D(car[0])-x[0]),float(D(car[1])-x[1]))*min(1,abs(math.sin(t)))
    if er>w[0] and cl>1e-3: w=(er,t,d,q)
print("carried, moved alike, at any angle:",n,"worst error x sine",w)
