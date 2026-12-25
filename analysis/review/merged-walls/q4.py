from q3 import *
from q3 import perm as _p, part
import q1
scenes=q1.scenes; scenes.clear()
CY=[(0,0),(1,0),(1,2),(0,2)]; PI=[(.3,0),(1,0),(1,2),(.3,2)]; CO=[(.3,0),(1.2,0),(1.,2),(.3,2)]
def sec(d,k,a,s):
    if k=='tube': return placed(d,d.output(d.insert(Node.tube(L(1.),TubeWindow.sweep(Formula.angle_in(s,deg)),L(.3))),0),up(0,a)) if 0 else None
    return part(d,{'cyl':CY,'pipe':PI,'cone':CO}[k],s,up(0,a))
F={'over2':[(0,120),(60,120)],'in3':[(0,180),(180,180),(30,60)],'in3open':[(0,90),(90,90),(30,40)],'over3':[(0,150),(120,150),(240,150)],'over3open':[(0,100),(60,100),(120,100)],'span':[(0,90),(90,90),(60,60)],'spanclosed':[(0,180),(180,180),(150,60)],'abut3':[(0,120),(120,120),(240,120)],'abut3open':[(0,60),(60,60),(120,60)],'same':[(0,180),(180,180),(0,180)]}
for k in ('cyl','pipe','cone'):
    for f,v in F.items(): _p(f'{k}_{f}',lambda d,k=k,v=v:[sec(d,k,a,s) for a,s in v],limit=6)
