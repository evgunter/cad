"""gen13.py <n> <seed>: holes that a cut meets from both sides: brackets back to back, nested, a groove with a bracket inside, each round one or two flats"""
from gen11 import *
n=int(sys.argv[1]); q=random.Random(int(sys.argv[2])); u=lambda a,b,d=2:round(q.uniform(a,b),d)
for k in range(n):
    kind=q.choice(['ball b','balld b','ballh b 25']); d=q.choice([.98,.95,.9]); rad=math.degrees(math.acos(d)); hh=math.sin(math.radians(rad)); C=-18
    holes=[]; r=q.random()<.5
    shape=q.choice(['bracket','two','facing','groove','groove+in','groove+out','arms'])
    if shape in('bracket','two','facing'): holes+=bracket(C,rad+5,hh+.07,3,r,.4,q.choice([.5,.8,1]))
    if shape=='two': holes+=bracket(C,rad+13,hh+.18,3,r,.4)
    if shape=='facing': holes+=bracket(C,rad+13,hh+.18,3,not r,.4)
    if shape.startswith('groove'):   # a square groove: an outer block less an inner one, so its edges are arcs
        a,h=rad+5,hh+.07
        holes.append(lambda i,t,a=a,h=h: f'sector {i}o {C-a-4+t} {C+a+4+t} {-h-.05} {h+.05} 0.6 1.7\nsector {i}i {C-a+t} {C+a+t} {-h} {h} 0.5 1.8\nsub {i} {i}o {i}i')
    if shape=='groove+in': holes.append(sec(C+rad*.3,C+rad*.6,-.04,.04,.5))
    if shape=='groove+out': holes.append(sec(C+100,C+110,.1,.2,.5))
    if shape=='arms': holes+=[sec(C-rad-6,C+rad+6,hh+.05,hh+.1,.4),sec(C-rad-6,C+rad+6,-hh-.1,-hh-.05,.4)]
    if q.random()<.4: holes.append(sec(C+u(60,280,0),C+300,u(-.5,.3),.35,.6))
    W=q.choice([150,100,80]); R=round(d/math.cos(math.radians(W/2)),4)
    tools=q.choice([[slab(C,0,d,.6,.6,.6)],[tri(C-W/2,C+W/2,R)],[slab(C,0,d,.6,.6,.6),slab(C+180,0,.95,.5,.5,.6)]])
    scene(f'both{k}_{shape}_{"wedge" if W and len(tools)==1 and "tri" in tools[0]("x",0) else len(tools)}',kind,holes,tools,[23]+q.sample([60,120,198,-90,-40],2),q.choice([None,None,('mirror','')]))
print('\n'.join(out))
