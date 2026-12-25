import math,random,json
from orc import *
random.seed(9)
O={'tri':([(0,0,0.),(4,0,0.),(0,3,0.)],1.0),'quarter':([(0,0,0.),(1,0,arc(90)),(0,1,0.)],2**.5-1),'eq':([(0,0,0.),(1,0,0.),(.5,.75**.5,0.)],.75**.5/3),'thin':([(0,0,0.),(4,0,0.),(3.6,1.,0.)],None)}
def dist(o,p):
    m=9
    for i in range(len(o)):
        s=side(o,i)
        if s[0]=='L': m=min(m,(p[0]-s[1][0])*s[3][0]+(p[1]-s[1][1])*s[3][1])
        else: m=min(m,s[2]-math.hypot(p[0]-s[1][0],p[1]-s[1][1]))
    return m
out=[];meta={}
ls=lambda l:' '.join(f"{x!r},{y!r},{q!r}" for x,y,q in l)
i=0
while i<150:
    n=random.choice(list(O)); o,l=O[n]
    if l is None: l=limit([o],[[1]*3],2.)
    H=4.;v=random.choice('fc');s=l*random.choice([.5,.9,.99]); kind=random.choice(['void','blind','top'])
    c=random.randrange(3); V=o[c]; # aim near a corner, inside
    cen=(sum(x[0] for x in o)/3,sum(x[1] for x in o)/3); t=random.uniform(.03,.6)
    p=(V[0]+(cen[0]-V[0])*t+random.uniform(-.1,.1)*l,V[1]+(cen[1]-V[1])*t+random.uniform(-.1,.1)*l)
    a=l*random.uniform(.03,.12); sq=[(p[0]-a,p[1]-a,0.),(p[0]+a,p[1]-a,0.),(p[0]+a,p[1]+a,0.),(p[0]-a,p[1]+a,0.)]
    if min(dist(o,q) for q in sq)<.02*l: continue
    d=s*random.uniform(.05,1.1)
    if kind=='void': z0,h=H-d-2*a,2*a
    elif kind=='blind': z0,h=-1.,H-d+1.
    else: z0,h=H-d,d+1.
    top=0 if kind=='top' else d; bot=d if kind=='top' else (d+2*a if kind=='void' else 9)
    def w(t):
        if t>=s: return 0
        return s-math.sqrt(s*s-(s-t)**2) if v=='f' else s-t
    # margin of closeness: worst at the top of the tool
    smp=[(x,y) for x in [p[0]-a+2*a*j/8 for j in range(9)] for y in [p[1]-a+2*a*j/8 for j in range(9)]]
    dm=min(dist(o,q) for q in smp); dM=max(dist(o,q) for q in smp)
    clear=dm>w(top); gone=dM<w(min(bot,s)) if bot<s else False
    id=f"v{i}_{n}_{kind}|{v}|{'clear' if clear else 'gone' if gone else 'cross'}|{s!r}"
    vol=4*a*a*(min(z0+h,H)-max(z0,0))
    meta[id]=dict(o=o,s=s,v=v,cl=clear,m=(dm-w(top))/s,tool=vol)
    sel='/'.join(f"{o[k][0]!r},{o[k][1]!r},4 {o[(k+1)%3][0]!r},{o[(k+1)%3][1]!r},4" for k in range(3))
    out.append(f"{id};f;0.02;P:0:4:{ls(o)}&S:{z0!r}:{h!r}:{ls(sq)};{v}:{s!r}:{sel}"); i+=1
open('V.txt','w').write('\n'.join(out)); json.dump(meta,open('V.json','w'))
from collections import Counter; print(Counter(k.split('|')[2]+k.split('_')[2].split('|')[0] for k in meta))
