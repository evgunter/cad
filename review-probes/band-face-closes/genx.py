import math
from orc import arc
H=4
def ls(l): return ' '.join(f"{v[0]!r},{v[1]!r},{(v[2] if len(v)>2 else 0.0)!r}" for v in l)
out=[]
def c(id,sol,steps,typ='f'): out.append(f"{id};{typ};0.02;{'&'.join(sol)};{'&'.join(steps)}")
P=lambda loops,z=0,h=4,op='P':f"{op}:{z}:{h}:{'/'.join(ls(l) for l in loops)}"
def tops(o,z,idx=None): return '/'.join(f"{o[i][0]!r},{o[i][1]!r},{z} {o[(i+1)%len(o)][0]!r},{o[(i+1)%len(o)][1]!r},{z}" for i in (idx or range(len(o))))
tri=[(0,0),(4,0),(0,3)]
sq=[(-9,-9),(20,-9),(20,9),(-9,9)]
q=[(0,0,0.),(1,0,arc(90)),(0,1,0.)]
# told far over the limit
for s in (1.05,2,10,1e3,1e6,1e10):
    for v in 'fc': c(f'far{s}{v}',[P([tri],0,4)],[f'{v}:{s}:T4'])
    c(f'farq{s}c',[P([q],0,4)],[f'c:{s}:T4'])
# two bosses, two limits: which is told
t2=[(8,0),(10,0),(8,1.5)]  # incircle .5
for v in 'fc':
  for s in (.45,.7,1.1,1.5):
    for nm,a,b in (('ab',tri,t2),('ba',t2,tri)):
      c(f'two{nm}{s}{v}',[P([sq],0,4),P([a],4,3,'U'),P([b],4,3,'U')],[f'{v}:{s}:T7'])
      c(f'two{nm}{s}{v}R',[P([sq],0,4),P([a],4,3,'U'),P([b],4,3,'U')],[f'{v}:{s}:RT7'])
# pockets: floors & foot of bosses
for v in 'fc':
  for s in (.45,.499,.501,.7,1.1):
    c(f'pock2{s}{v}',[P([sq],0,6),P([tri],3,6,'S'),P([t2],3,6,'S')],[f'{v}:{s}:T3'])
# boss foot between: a boss near the plate's rim, foot and rim
bs=[(-8,-3),(-3,-3),(-3,3),(-8,3)]
for v in 'fc':
  for s in (.3,.49,.51,.8):
    c(f'footrim{s}{v}',[P([sq],0,4),P([bs],4,3,'U')],[f'{v}:{s}:T4'])
# trench between two bosses: feet meet
b1=[(0,0),(3,0),(3,3),(0,3)]; b2=[(3.6,0),(6,0),(6,3),(3.6,3)]
for v in 'fc':
  for s in (.25,.299,.301,.5):
    c(f'feet{s}{v}',[P([sq],0,4),P([b1],4,3,'U'),P([b2],4,3,'U')],[f'{v}:{s}:T4.'+'0'])
# sequence: one edge, then the others; a rim then again
for v in 'fc':
  for s1,s2 in ((.3,.3),(.5,.9),(.9,.9),(.99,.5)):
    # first edge 0 alone (cut off at walls), then the two others on the new face
    c(f'seq{s1}_{s2}{v}',[P([tri],0,4)],[f'{v}:{s1}:{tops(tri,4,[0])}', f'{v}:{s2}:{tops([(0,s1),(4,s1)],4,[0]) if 0 else "4,%r,4 0,3,4"%0 if 0 else ("%r,%r,4 0,3,4/0,3,4 0,%r,4"%(4-4*s1/3,s1,s1))}'])
  # whole rim, then the rim of the remaining face (sharp edges only for chamfer)
  for s1,s2 in ((.4,.3),(.4,.59),(.4,.61),(.4,1.2)):
    r=s1; it=[(r,r),(4-3*r,r),(r,3-2*r)]
    c(f'rim2{s1}_{s2}{v}',[P([tri],0,4)],[f'{v}:{s1}:T4',f'c:{s2}:{tops(it,4)}'])
# every edge
for nm,o in (('tri',tri),('quarter',q),('arrow',[(0,0),(4,0),(1.2,1),(0,3)])):
  for v in 'fc':
    for s in (.3,.41,.42,.6,.99,1.01): c(f'all{nm}{s}{v}',[P([o],0,5)],[f'{v}:{s}:A']); c(f'all{nm}{s}{v}R',[P([o],0,5)],[f'{v}:{s}:RA'])
# interval
for nm,o,l in (('tri',tri,1.0),('quarter',q,2**.5-1),('half',[(-1,0,0.),(1,0,arc(180))],.5),('biteTop',[(0,0,0.),(2,0,0.),(2,1,-arc(60)),(0,1,0.)],.3660254037844387)):
  for v in 'fc':
    for k in (.5,.999,1.001,1.3): c(f'iv_{nm}_{k}{v}',[P([o],0,4)],[f'{v}:{l*k!r}:T4'],'i'); c(f'fl_{nm}_{k}{v}',[P([o],0,4)],[f'{v}:{l*k!r}:T4'])
# scale
for sc in (1e-3,1e3):
  o=[(x*sc,y*sc) for x,y in tri]
  for v in 'fc':
    for k in (.999,1.001): c(f'sc{sc}_{k}{v}',[P([o],0,4*sc)],[f'{v}:{k*sc!r}:T{4*sc}'])
# lying flat corridors: closing sides already parallel; slabs
rect=[(0,0),(5,0),(5,1),(0,1)]
for v in 'fc':
  for s in (.4999,.5,.5001,.8): c(f'rect{s}{v}',[P([rect],0,4)],[f'{v}:{s}:T4'])
open('X.txt','w').write('\n'.join(out)); print(len(out))
