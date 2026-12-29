# more shapes whose round leaves the plane level: cylinder (long rounded bar across a plate), sphere-ish shallow dome rim
from near import *
def bar(g,dz):   # bar along y with a rounded bottom edge; plate side x=g beside it, plate tongue under it at one end
    def b(doc):
        u=ext(doc,6,loop([(-2,0),(0,0,T),(RR,RR),(RR,1),(-2,1)]))   # y -6..0
        n=ext(doc,1,loop([(-3,-3),(3,-3),(3,-1,1),(3,1),(3,2),(g+.5,2),(g,1,0),(g+.5,0),(g+.5,-2),(-3,-2)]))
        return [(n,ID),(u,fmul(slid(0,3,1+dz),UP))]
    return b
for g in (1e-5,1e-6,1e-3):
  for dz in (0,-.5*EPS):
    s,x,n=check(bar(g,dz)); print('bar, corner of plate at',g,dz,s,n,'height of round there %.2g eps'%(g*g/2/RR/EPS+dz/EPS),x[:2])
