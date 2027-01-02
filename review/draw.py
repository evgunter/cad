"""Draws faces. usage: draw.py SEED COUNT MODE > faces.txt
MODE: all   every parameter moves at once
      one   one parameter of each face moves (named in the face)
      box   as all, over a box"""
import sys,random,math
from math import pi
seed,count,mode=int(sys.argv[1]),int(sys.argv[2]),sys.argv[3]
R=random.Random(seed)
def ed(lean,about,d,corner='x',split=0.0):
    return [lean,about,d,(lean in (0.0,pi)),corner,split]
above=lambda s,c='x':ed(0.0,R.uniform(-3,3),s,c)
below=lambda s,c='x':ed(pi,R.uniform(-3,3),-s,c)
east=lambda u,c='x':ed(pi/2,u+pi/2,0.0,c)
west=lambda u,c='x':ed(pi/2,u-pi/2,0.0,c)
def rect(lo,hi,u0,u1): return [above(lo),west(u1),below(hi),east(u0)]
def hole(lo,hi,u0,u1):
    # the outside of a rectangle, run the other way: every corner reflex
    return [below(lo,'r'),west(u0,'r'),above(hi,'r'),east(u1,'r')]
def draw(kind):
    u=R.uniform(-3,3)
    if kind=='rect':
        lo=R.uniform(-.95,.8); return [rect(lo,R.uniform(lo+.02,.99),u,u+R.uniform(.05,2.9))]
    if kind=='sliver':
        lo=R.uniform(-.95,.9); t=10**R.uniform(-5,-2)
        return [rect(lo,lo+t,u,u+R.uniform(.5,2)) if R.random()<.5 else rect(lo,lo+.08,u,u+t)]
    if kind=='polerect':
        g=10**R.uniform(-5,-1); return [rect(1-g,1-g*R.uniform(.05,.8),u,u+R.uniform(.3,2.9))]
    if kind=='sector': return [[above(R.uniform(-.9,.95)),west(u+R.uniform(.1,2.9)),east(u)]]
    if kind=='capiso': return [[above(R.uniform(-.95,.97))]]
    if kind=='zone':
        lo=R.uniform(-.95,.8); return [[above(lo)],[below(R.uniform(lo+.02,.99))]]
    if kind=='ell':   # an L of parallels and meridians, one corner reflex
        a,b,c=sorted(R.uniform(-.9,.9) for _ in range(3))
        if min(b-a,c-b)<.05: return draw(kind)
        d,e=R.uniform(.2,1.2),R.uniform(.2,1.2)
        return [[above(a),west(u+d+e),below(b,'r'),west(u+d),below(c),east(u)]]
    if kind=='zonehole':
        return [[above(-.6)],[below(.9)],hole(-.2,.4,u,u+R.uniform(.3,2.5))]
    if kind=='aslantcap':
        return [[ed(R.uniform(.05,pi-.05),u,R.uniform(-.95,.95))]]
    if kind=='throughpole':   # the section passes the pole at a distance
        t=R.uniform(.1,pi/2); g=10**R.uniform(-6,-1)*R.choice([-1,1])
        return [[ed(t,u,math.cos(t+g))]]
    if kind=='bothpoles':  # all but a small cap
        return [[ed(R.uniform(.3,pi-.3),u,-R.uniform(.9,.999))]]
    if kind=='aslantzone':
        return [[ed(R.uniform(.02,.4),u,-R.uniform(.1,.5))],[ed(pi-R.uniform(.02,.4),R.uniform(-3,3),-R.uniform(.6,.85))]]
    if kind=='lens': return [[ed(R.uniform(.2,.9),u,R.uniform(.1,.7)),east(u+R.uniform(-.8,.8)-pi/2)]]
    if kind=='triangle':
        return [[ed(R.uniform(.9,1.5),u+j*2*pi/3+R.uniform(-.3,.3),R.uniform(-.1,.2)) for j in range(3)]]
    if kind=='trihole':
        t=[[ed(R.uniform(.9,1.5),u+j*2*pi/3+R.uniform(-.2,.2),R.uniform(.1,.2)) for j in range(3)]]
        h=[ed(pi-e[0],e[1]+pi,-e[2],'r') for e in t[0]][::-1]
        return [[above(-.8)],h]
    if kind=='holecaps':
        return [[ed(R.uniform(1.2,1.9),u+j*2*pi/3,-R.uniform(.9,.99))] for j in range(3)]
    if kind=='slant': # rectangle with its foot aslant
        return [[ed(R.uniform(.05,.5),u+R.uniform(-3,3),R.uniform(-.3,.2)),west(u+R.uniform(.3,2.5)),below(R.uniform(.75,.95)),east(u)]]
    if kind=='splitrim':
        s=R.uniform(.7,2); e=above(R.uniform(-.8,.8),'s'); e[5]=s
        g=list(e); g[5]=s+R.uniform(2.,4); return [[e,g]]
    if kind=='nearflat': # a section all but through both poles, or all but level
        t=R.choice([pi/2-10**R.uniform(-6,-2),10**R.uniform(-6,-2)])
        return [[ed(t,u,R.uniform(-.5,.7))]]
KINDS='rect sliver polerect sector capiso zone ell zonehole aslantcap throughpole bothpoles aslantzone lens triangle trihole holecaps slant splitrim nearflat'.split()
def ratio():
    r=R.random()
    if r<.08: return 1.0
    if r<.18: return 1+R.choice([-1,1])*10**R.uniform(-12,-1)
    if r<.3: return R.choice([.01,100.,.1,10.])
    return 10**R.uniform(-2,2)
for i in range(count):
    kind=KINDS[i%len(KINDS)]; loops=draw(kind)
    k=ratio(); a=10**R.uniform(-.7,.7); far=R.choice([0,1,1,1e3,1e5]) if mode!='box' else 1
    nums=[R.uniform(-far,far) for _ in range(3)]+[R.uniform(0,3),R.uniform(-3,3),a,a if k==1.0 else a*k]
    names=['cx','cy','cz','th','ph','a','p']
    for li,l in enumerate(loops):
        for ei,e in enumerate(l):
            nums+=e[:3]+[e[5]]; names+=[f'{li}.{ei}.{x}' for x in('lean','about','d','split')]
    scale=[a]*3+[1,1,a,a*k]+[1]*(len(nums)-7)
    # a flat or slender face's edges may not turn by as much
    live=[j for j,nm in enumerate(names) if not nm.endswith('split') or any(e[4]=='s' for l in loops for e in l)]
    if mode=='one': hot={R.choice(live)}
    else: hot=set(live)
    tan=[R.uniform(-1,1)*s if j in hot else 0.0 for j,s in enumerate(scale)]
    if mode=='one': tan=[math.copysign(s,t) if t else 0.0 for s,t in zip(scale,tan)]
    # the two arcs of one rim stay on one plane
    for li,l in enumerate(loops):
        for ei,e in enumerate(l):
            if e[4]=='s' and ei+1<len(l):
                b=names.index(f'{li}.{ei}.lean'); tan[b+4:b+7]=tan[b:b+3]
    w=10**R.uniform(-9,-4)*min(k,1/k) if mode=='box' else 0.0
    nm=f'{i}:{kind}:k={k:.3g}:far={far:g}'+(':'+names[next(iter(hot))] if mode=='one' else '')
    q=lambda j:f'{nums[j]!r} {tan[j]!r}'
    print('face',nm,int(R.random()<.3),repr(w)); print(*[q(j) for j in range(7)]); print(len(loops)); j=7
    for l in loops:
        print(len(l))
        for e in l:
            print(q(j),q(j+1),q(j+2),int(e[3]),e[4],q(j+3),int(R.random()<.6)); j+=4
