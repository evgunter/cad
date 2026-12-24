from lib import *
from n1 import col,con,az,R
scenes={}
def sc(name,f,**k):
    def g():
        d=Doc(); return sig(d,f(d),**k)
    scenes[name]=g
r2=math.sqrt(.5)
# a square bar inside the cylinder whose edge lies on the wall along a ruling: x' axis = inward diagonal
def bar(d,y0,y1,s=.6,inside=True):
    t=-1 if inside else 1
    # profile corner at (1,0) in xz, sides along (t*r2, r2) and (t*r2,-r2); extruded along y
    p=d.insert(Node.polygon([(L(0),L(0)),(L(s),L(0)),(L(s),L(s)),(L(0),L(s))]))
    b=d.insert(Node.extrude(p,L(y1-y0)))
    # z of the sketch along +y: x=(t r2,0,r2) , y = z cross x
    z=(0,1,0); x=(t*r2,0,r2); y=(z[1]*x[2]-z[2]*x[1],z[2]*x[0]-z[0]*x[2],z[0]*x[1]-z[1]*x[0])
    # keep the corner the one nearest the axis side
    return placed(d,b,axes_at((1.,y0,0.),x,y))
for a in (0,90,200):
    for nm,(y0,y1) in {'mid':(.5,1.5),'foot':(0,1.2),'top':(.7,2),'full':(0,2),'past':(-.5,1.2),'through':(-.5,2.5)}.items():
        for ins in (True,False):
            for op in 'USX':
                if op=='X' and not ins: continue
                sc(f'bar{op}_{nm}_{"in" if ins else "out"}_{a}',lambda d,a=a,y0=y0,y1=y1,ins=ins,op=op:{'U':U,'S':S,'X':X}[op](d,col(d,a,0),bar(d,y0,y1,.6,ins)))
