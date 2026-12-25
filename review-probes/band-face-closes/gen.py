import math,random,json,sys
from orc import *
H=4.0
def L(*p): return [(x,y,0.0) for x,y in p]
def ls(l): return ' '.join(f"{x!r},{y!r},{q!r}" for x,y,q in l)
star=lambda n,a,b:[( (a if i%2==0 else b)*math.cos(math.pi*i/n+.1),(a if i%2==0 else b)*math.sin(math.pi*i/n+.1),0.0) for i in range(2*n)]
circ=lambda x,y,r,cw=1:[(x-r,y,-1.0 if cw else 1.0),(x+r,y,-1.0 if cw else 1.0)]
single={
 'sliver1':L((0,0),(1,0),(.5,.1)),'sliver2':L((0,0),(4,0),(3.9,.4)),
 'star5':star(5,1,.45),'star4':star(4,1,.6),'star3':star(3,1,.7),
 'biteTop':[(0,0,0),(2,0,0),(2,1,-arc(60)),(0,1,0)],
 'bumpTop':[(0,0,0),(2,0,0),(2,1,arc(60)),(0,1,0)],
 'deltoid':[(1,0,-arc(40)),(-.5,.866,-arc(40)),(-.5,-.866,-arc(40))],
 'fatTri':[(1,0,arc(50)),(-.5,.866,arc(50)),(-.5,-.866,arc(50))],
 'slot':[(0,0,0),(2,0,arc(180)),(2,1,0),(0,1,arc(180))],
 'halfSlot':[(0,0,0),(2,0,arc(180)),(2,1,0),(0,1,0)],
 'dumbbell':L((0,0),(2,0),(2,.8),(3,.8),(3,0),(5,0),(5,2),(3,2),(3,1.2),(2,1.2),(2,2),(0,2)),
 'dumbOff':L((0,0),(2,0),(2,.8),(3,.8),(3,.1),(5,0),(5,2),(3,2.1),(3,1.2),(2.1,1.2),(2,2),(0,2)),
 'peanut':[(-1,-1,arc(60)),(0,-1+.001,0),(1,-1,arc(60)),(1,1,0),(-1,1,0)],
 'ell':L((0,0),(2,0),(2,.7),(.6,.7),(.6,2),(0,2)),
 'comb':L((0,0),(3,0),(3,2),(2.4,2),(2.4,.5),(1.8,.5),(1.8,2),(1.1,2),(1.1,.5),(.6,.5),(.6,2),(0,2)),
 'quarter':[(0,0,0),(1,0,arc(90)),(0,1,0)],
 'lens':[(0,-.866,arc(120)),(0,.866,arc(120))],
 'moon':[(0,-.866,arc(240)),(0,.866,-arc(120))],
 'waist':[(0,0,-arc(70)),(3,0,0),(3,1.8,-arc(70)),(0,1.8,0)],
 'biteDeep':[(-2,-1.2,0),(2,-1.2,0),(2,0,0),(.5,0,-arc(180)),(-.5,0,0),(-2,0,0)],
}
hole={
 'frame':[L((-1,-1),(1,-1),(1,1),(-1,1)),L((-.8,-.8),(-.8,.8),(.8,.8),(.8,-.8))],
 'frameOff':[L((-1,-1),(1,-1),(1,1),(-1,1)),L((-.8,-.6),(-.8,.5),(.6,.5),(.6,-.6))],
 'triTri':[L((0,0),(4,0),(0,3)),L((.6,.6),(.6,1.4),(1.6,.6))],
 'sqCirc':[L((-1,-1),(1,-1),(1,1),(-1,1)),circ(-.4,0,.3)],
 'triCirc':[L((0,0),(4,0),(0,3)),circ(1,1,.5)],
 'pieCirc':[[(0,0,0),(1,0,arc(90)),(0,1,0)],circ(.4,.4,.15)],
 'sqSlot':[L((-2,-1),(2,-1),(2,1),(-2,1)),[(-1,.7,0),(1,.7,-arc(180)),(1,.3,0),(-1,.3,-arc(180))]],
 'sqSqTilt':[L((-1,-1),(1,-1),(1,1),(-1,1)),L((-.7,0),(0,.7),(.7,0),(0,-.7))],
}
random.seed(int(sys.argv[2]) if len(sys.argv)>2 else 1)
def rnd(i):
    while 1:
        n=random.choice([3,3,4,5,6,7]); a=sorted(random.uniform(0,2*math.pi) for _ in range(n))
        if min((a[(j+1)%n]-a[j])%(2*math.pi) for j in range(n))<.25: continue
        if max((a[(j+1)%n]-a[j])%(2*math.pi) for j in range(n))>2.8: continue
        o=[(r*math.cos(t),r*math.sin(t),random.choice([0,0,arc(random.uniform(-70,110))])) for t in a for r in [random.uniform(.4,1.2)]]
        if valid([o],[[1]*n],1e-6,200): return o
metas={}
out=[]
def emit(name,loops,mvs,sizes,verbs='fc',typ='f'):
    key=name
    lim=limit(loops,mvs,2.5)
    if lim is None: return
    metas[key]=dict(loops=loops,mvs=mvs,lim=lim)
    # selection
    if all(all(m) for m in mvs): sel=['T4.0','RT4.0']
    else:
        s='/'.join(f"{o[i][0]!r},{o[i][1]!r},4 {o[(i+1)%len(o)][0]!r},{o[(i+1)%len(o)][1]!r},4" for o,m in zip(loops,mvs) for i in range(len(o)) if m[i])
        sel=[s,'R'+s]
    lp='/'.join(ls(o) for o in loops)
    for v in verbs:
        for j,(tag,f) in enumerate(sizes):
            size=f(lim)
            out.append(f"{key}|{v}|{tag}|{size!r};{typ};0.02;P:0:4:{lp};{v}:{size!r}:{sel[j%2]}")
mul=lambda k:(f"x{k}",lambda l:l*k)
add=lambda d:(f"+{d:g}",lambda l:l+d)
base=[mul(.4),mul(.9),mul(.999),mul(1.001),mul(1.2),mul(1.9)]
mode=sys.argv[1]
if mode=='A':
    for n,o in single.items(): emit(n,[o],[[1]*len(o)],base)
    for n,l in hole.items(): emit(n,l,[[1]*len(o) for o in l],base+[mul(3.0)])
if mode=='R':
    for i in range(40):
        o=rnd(i); emit(f"rnd{sys.argv[2]}_{i}",[o],[[1]*len(o)],[mul(.5),mul(.999),mul(1.001),mul(1.4)])
if mode=='S':
    pool=[x for x in single.items() if 'lot' not in x[0]]
    for i in range(45):
        n,o=random.choice(pool+[('r',None)]*6)
        if o is None: o=rnd(i)
        k=random.randint(1,len(o)-1); s=set(random.sample(range(len(o)),k))
        emit(f"sub{i}_{n}_{''.join('1' if j in s else '0' for j in range(len(o)))}",[o],[[1 if j in s else 0 for j in range(len(o))]],[mul(.5),mul(.999),mul(1.001),mul(1.5)])
if mode=='B':
    near=[add(d) for d in (-1e-7,-3e-9,-1e-9,-5e-10,-1e-10,0,1e-10,5e-10,3e-9,1e-7)]
    # exact limits by hand
    
    def ex(name,loops,lim):
        global limit
        keep=limit; limit=lambda *a:lim
        emit(name,loops,[[1]*len(o) for o in loops],near); limit=keep
    ex('tri345',[L((0,0),(4,0),(0,3))],1.0)
    ex('quarter',[single['quarter']],2**.5-1)
    s=math.radians(30); r=1/math.sin(s); d=r*(1-math.cos(s)) # chord 2, bite 60deg
    ex('biteTop',[single['biteTop']],(1-d)/2)
    ex('dumbbell',[single['dumbbell']],.2)
    ex('ell',[single['ell']],.3)
    ex('sqSlotB',[L((-2,-1),(2,-1),(2,1),(-2,1)),hole['sqSlot'][1]],.15)
    ex('frame',hole['frame'],.1)
open(f"{mode}{sys.argv[2] if len(sys.argv)>2 else ''}.txt",'w').write('\n'.join(out))
json.dump(metas,open(f"{mode}{sys.argv[2] if len(sys.argv)>2 else ''}.json",'w'))
print(len(out)); print({k:m['lim'] for k,m in metas.items()} if mode in'AB' else [round(m['lim'],4) if m['lim'] else None for m in metas.values()])
