"""zn_rims.py: a bored ball against one tool that has (1) a flat whose cut of the ball crosses no edge, so the kernel's own cut ends on both rims at azimuth 0, and (2) a feature on the rim: a side through that very end, or a wall or flat along the rim itself"""
import sys; sys.argv=['x','none']
from zn_gen import *
H=math.sqrt(3)/2; UP=(0,0,-1)
def bx(i,x0,x1,y0,y1,z0,z1): return f'ext {i} {fr(((0.,y0,0.),X,UP))} {y1-y0!r} '+' '.join(f'{a!r},{b!r},0.0' for a,b in ((x0,-z1),(x1,-z1),(x1,-z0),(x0,-z0)))
def go(name,T,join,bt=0,st=0):
    S=[ball('b0',(0,0,0),1.,Y,bt,X),rod('h',(0,0,0),Y,st,.5,3.,X)]
    scene(name,S+T,['S b b0 h']+join+['S =Sbt b t','S =Stb t b','I =Ibt b t','I =Itb t b','U =Ubt b t','U =Utb t b'])
slab=lambda i='s':bx(i,.9,1.6,-.6,.6,-.6,.6)
wide=lambda i='s':bx(i,.9,1.6,-1.6,1.6,-.6,.6)
J=['U t s k']
for st in (0,30):
  for bt in (0,40):
    n=f'{bt}_{st}'
    for e in (0,1e-9,-1e-9,1e-7,1e-4,.05): # (b) the step's side z = e; the cut's end is (.5, H, 0)
        go(f'side{e}_{n}',[wide(),bx('k',.2,1.,.7,1.3,e,.4)],J,bt,st)
    for x in (.5,.45,.55): go(f'corner{x}_{n}',[wide(),bx('k',x,1.,.7,1.3,0.,.4)],J,bt,st)
    go(f'edgeon_{n}',[wide(),bx('k',.2,1.,H,1.3,0.,.4)],J,bt,st)      # an edge through the end, its flat holding the rim
    go(f'flatrim_{n}',[wide(),bx('k',.2,1.,H,1.3,-.2,.4)],J,bt,st)     # part of the rim on a flat
    go(f'plate_{n}',[wide(),bx('k',-1.2,1.,H,1.3,-1.2,1.2)],J,bt,st)  # the whole rim on a flat
    for tt in (0,30,90):
        # the bore's own wall in the tool: a plug through, flush, short; and the plug with the ball's caps
        go(f'plug_{tt}_{n}',[wide(),rod('k',(0,0,0),Y,tt,.5,3.2,X),bx('m',.0,1.,1.2,1.5,-.1,.1)],['U t s m k'],bt,st)
        go(f'flush_{tt}_{n}',[slab(),rod('k',(0,0,0),Y,tt,.5,2*H,X)],J,bt,st)
        go(f'short_{tt}_{n}',[slab(),rod('k',(0,0,0),Y,tt,.5,1.,X)],J,bt,st)
        go(f'out_{tt}_{n}',[slab(),rod('k',(0,H+.3,0),Y,tt,.5,.6,X)],J,bt,st)
        go(f'capped_{tt}_{n}',[slab(),ball('c',(0,0,0),1.,Y,tt,X),rod('q',(0,0,0),Y,tt,.5,3.,X)],['I k c q','U t s k'],bt,st)
        # half the bore's wall
        go(f'half_{tt}_{n}',[slab(),rod('q',(0,0,0),Y,tt,.5,3.,X),bx('m',0.,2.,-2.,2.,-1.,1.)],['S k q m','U t s k'],bt,st)
        go(f'halff_{tt}_{n}',[slab(),rod('q',(0,0,0),Y,tt,.5,3.,X),bx('m',-2.,.1,-2.,2.,-1.,1.)],['S k q m','U t s k'],bt,st)
print('\n'.join(out))
