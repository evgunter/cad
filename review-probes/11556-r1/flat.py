# the band case with flat and with round walls: a foot with a bevel at 30 deg by the notch, its rim g off the notch's edge
from near5 import *
def flat(a,g,dz):
    def f(doc):
        n=ext(doc,1,loop([(-2,-2),(3,-2),(3,2),(g,2),(g,-.8),(-2,-.8)]))
        # side view in (x,z), extruded along y from 1 to -1.5
        u=ext(doc,2.5,loop([(-1.5,0),(0,0),(.5*math.cos(a),.5*math.sin(a)),(.5*math.cos(a),1),(-1.5,1)]))
        return [(n,ID),(u,fmul(slid(0,1,1+dz),UP))]
    return f
a=math.radians(30)
for t in (0,1):
  for h in (.5,3,5.8,6.5,7.5,9,12):   # height eps
    g=h*EPS/math.tan(a); 
    for nm,b in (('flat',flat(a,g,0)),('cone',scene(a,a,.5,g,0))):
        s,x,n=check(b,t); print(nm,'t',t,'edge to rim %.1f eps, edge to wall %.1f eps'%(g/EPS,h*math.cos(a)),s,n,len(x),sorted({l.split('look: ')[-1][:150] for l in check.full})[:2] if nm=='flat' else '')
