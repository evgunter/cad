import sys; sys.path.insert(0,'/root/.local/share/cad-work/review-12174-scratch')
from meet import *
random.seed(20261229)
def draw(kscale,dscale,angle=None):
    h=random.uniform(0,2*math.pi); t=angle if angle is not None else random.uniform(0.02,3.12)
    k=[random.choice([0,1,-1])*10**random.uniform(*kscale) for _ in 'ab']
    d=[random.choice([1,-1])*10**random.uniform(*dscale) for _ in 'ab']
    if random.random()<.4: d[1]=d[0]*random.choice([1,-1])
    return ((math.cos(h),math.sin(h)),k[0],d[0]),((math.cos(h+t),math.sin(h+t)),k[1],d[1])
# A: refusals (clear==0) of pairs whose true same-sense crossing exists
tot=ok=0; miss={}
worst=(0,);N=200000
for _ in range(N):
    a,b=draw((-1,1.5),(-2.5,-0.3))
    if 1+a[1]*a[2]<=0.05 or 1+b[1]*b[2]<=0.05: continue
    at=(0.0,0.0)
    x=ref(at,a,b); r,clear,st=meet(at,a,b)
    if x is None: 
        if clear>1e-6: print("ACCEPTS a pair that does not cross",a,b,clear)
        continue
    tot+=1
    # sampled straight path: least sine of the linear motion
    key=None
    if clear<1e-9:
        path=all(ref(at,(a[0],a[1],a[2]*s/40),(b[0],b[1],b[2]*s/40)) is not None for s in range(1,41))
        neg=(a[0][0]*b[0][0]+a[0][1]*b[0][1])<0
        opp=(a[2]*b[2]<0)^neg
        key=(path,'opposite' if opp else 'same', 'equal|d|' if abs(a[2])==abs(b[2]) else 'unlike')
        miss[key]=miss.get(key,0)+1
        r2,c2,_=meet(at,a,b,(0,1,0)); 
        if c2>1e-3: miss[key+('other order answers',)]=miss.get(key+('other order answers',),0)+1
    else:
        ok+=1; e=err(r,x,at)/(1+math.hypot(*map(float,x)))*min(1,clear)
        if e>worst[0]: worst=(e,a,b,clear)
print("true crossings",tot,"answered",ok,"refused",miss); print("worst err*clear/(1+|x|)",worst)
