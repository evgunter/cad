import sys; sys.path.insert(0,'/root/.local/share/cad-work/review-12174-scratch')
from meet import *
random.seed(7)
def nrm(h): return (math.cos(h),math.sin(h))
def bump(x,n):
    for _ in range(abs(n)): x=math.nextafter(x,math.inf if n>0 else -math.inf)
    return x
# radii 1e-4 beside 1e3, all picks, near each switch
w={}
for _ in range(60000):
    at=(random.uniform(0,2),random.uniform(-1,1)); h=random.uniform(0,6.283)
    r=[10**random.uniform(-4,3) for _ in 'ab']
    if random.random()<.3: r=[1e-4,1e3]
    k=[random.choice([1,-1])/x for x in r]
    sw=random.choice(['turn','order','common','smooth'])
    t={'turn':math.pi/2+random.choice([0,1e-16,-1e-16,1e-12,-1e-12]),'smooth':random.choice([1,-1])*10**random.uniform(-7,-2)}.get(sw,random.uniform(.05,3.09))
    lim=min(r)*.9
    d=random.choice([1,-1])*lim*random.uniform(.01,1)
    if sw=='order': d2=random.choice([1,-1])*bump(abs(d),random.randint(-2,2))
    elif sw=='common': d2=random.choice([0.0,1e-17,-1e-17,1e-13,-1e-13])
    else: d2=random.choice([d,-d,d*.7])
    a=(nrm(h),k[0],d); b=(nrm(h+t),k[1],d2)
    if min(1+k[0]*d,1+k[1]*d2)<.05: continue
    x=ref(at,a,b)
    if x is None: continue
    for f in [(0,0,0),(0,1,0),(0,0,1),(0,1,1)]:
        q,c,st=meet(at,a,b,f)
        if not c>1e-7: 
            w[(sw,f,'refuses')]=w.get((sw,f,'refuses'),0)+1; continue
        e=err(q,x,at); 
        o=w.get((sw,f),(0,)); 
        if e>o[0]: w[(sw,f)]=(e,c,max(r),min(r),abs(d))
for kk in sorted(w,key=str): print(kk,w[kk])
