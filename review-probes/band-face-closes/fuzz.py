import random,math,time,sys
from orc import *; from port import port
random.seed(int(sys.argv[1])); t0=time.time(); n=bad=skip=0
while time.time()-t0<100:
    k=random.randint(3,9); a=sorted(random.uniform(0,TAU) for _ in range(k))
    g=[(a[(j+1)%k]-a[j])%TAU for j in range(k)]
    if min(g)<.12 or max(g)>2.9: continue
    o=[(r*math.cos(t),r*math.sin(t),random.choice([0,0,arc(random.uniform(-120,200))])) for t in a for r in [random.uniform(.25,1.2)]]
    loops=[o]
    if random.random()<.3:
        r=random.uniform(.05,.2);c=(random.uniform(-.3,.3),random.uniform(-.3,.3));m=random.choice([3,4,5]);
        loops.append([(c[0]+r*math.cos(-TAU*j/m+.3),c[1]+r*math.sin(-TAU*j/m+.3),0.) for j in range(m)])
    mv=[[1]*len(l) for l in loops]
    if not valid(loops,mv,1e-7,300): continue
    # true limit by monotone scan
    lim=limit(loops,mv,1.5,150)
    if lim is None or lim<1e-3: continue
    for f in (.2,.6,.9,.995,1.005,1.1,1.5,2,3):
        n+=1
        try: p=port(loops,lim*f)
        except Exception as e: print('EXC',repr(e)[:60]); continue
        op=p[0]>0 and not p[1]
        if op!=(f<1):
            bad+=1
            if bad<25: print('single' if len(loops)==1 else 'holed',f,round(lim,5),p,loops if len(loops)==1 else '')
print(n,'readings',bad,'bad')
