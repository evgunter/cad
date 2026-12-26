"""the least scenes of PR 11398's review: a hole main drops, a round hole, a bracket and a far-faced wedge"""
import sys; sys.argv=['x']
from gen11 import *
scene('roundhole','ball b',[peg(.05,100,0,.2,.4)],[slab(0,0,.95,.6,.6,.6)],[23,5,60,180])
scene('squarehole','ball b',[sec(97,103,.15,.25,.4)],[slab(0,0,.95,.6,.6,.6)],[23,5,60,180])
scene('pierceaxial','ball b',[rod(.2,0,0,-2,2)],[slab(0,0,.95,.6,.6,.6)],[23,5,60,180])
for nm,hs in (('in',[sec(-3,3,-.1,.1,.4)]),('inoff',[sec(3,8,-.05,.05,.4)]),('out',[sec(100,110,.1,.2,.5)]),('in+out',[sec(3,8,-.05,.05,.4),sec(100,110,.1,.2,.5)]),('in+outb',[sec(3,8,-.05,.05,.4),sec(-110,-100,.1,.2,.5)]),('inb+out',[sec(-8,-3,-.05,.05,.4),sec(100,110,.1,.2,.5)])):
    scene('drop_'+nm,'ball b',hs,[slab(0,0,.95,.6,.6,.6)],[5,60,180])
for rising in (True,False): scene(f'bracket_far_{rising}','ball b',bracket(0,31,.5,3,rising,.4),[tri(-50,50,1.45)],[5,60,180])
print('\n'.join(out))
