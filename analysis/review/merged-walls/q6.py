from q3 import *
from q1 import perm as _p
import q1
scenes=q1.scenes; scenes.clear()
def tip(d,a,y0,r,h,y1=None):  # a cone to its apex, axis y
    return rev(d,[(0,0),(r,0),(0,h)],axes_at((0,y0,0),az(a),(0,1,0)))
def wed(d,a0,a1,y0,y1,R=3.):  # wedge whose sides hold the axis
    p=lambda a:(R*math.cos(math.radians(a)),R*math.sin(math.radians(a)))
    pts=[(0,0),p(a0),p((a0+a1)/2) if a1-a0>=120 else None,p(a1)]
    b=d.insert(Node.extrude(d.insert(Node.polygon([(L(q[0]),L(q[1])) for q in pts if q])),L(y1-y0)))
    return placed(d,b,axes_at((0,y0,0),(0,0,1),(1,0,0)))
slab=lambda d,y0,y1:box(d,(-3,3),(y0,y1),(-3,3))
fr=lambda d,a,y0,r0,r1,h:con(d,a,y0,r0,r1,h)
for a in (0,40,200):
    C=lambda d,a=a:tip(d,a,0,1.2,2.4)
    _p(f'w1_{a}',lambda d,C=C:[C(d),wed(d,10,60,1,4),wed(d,100,150,-1,1.5)],op='subtract')
    _p(f'w1low_{a}',lambda d,C=C:[C(d),wed(d,10,60,.5,1),wed(d,30,150,.8,1.5)],op='subtract')
    _p(f'whalf_{a}',lambda d,C=C:[C(d),wed(d,10,190,1,4),wed(d,200,250,-1,1.5)],op='subtract')
    _p(f'wtwo_{a}',lambda d,C=C:[C(d),wed(d,10,60,1,4),wed(d,60,150,1,4),wed(d,150,200,.4,4)],op='subtract')
    _p(f'wquart_{a}',lambda d,C=C:[C(d),wed(d,10,100,-1,4),wed(d,100,190,-1,4)],op='subtract')
    _p(f'wover_{a}',lambda d,C=C:[C(d),wed(d,10,100,-1,4),wed(d,60,150,-1,4),slab(d,-1,.2)],op='subtract')
    _p(f'stack_{a}',lambda d,a=a:[fr(d,0,0,1.8,1.2,1.2),tip(d,a,1.2,1.2,2.4),wed(d,10,60,.5,4)])
    _p(f'stack3_{a}',lambda d,a=a:[fr(d,0,-1.2,2.4,1.8,1.2),fr(d,30,0,1.8,1.2,1.2),tip(d,a,1.2,1.2,2.4),wed(d,10,60,.5,4)])
    _p(f'tiphalves_{a}',lambda d,a=a:[part(d,[(0,0),(1.2,0),(0,2.4)],180,up(0,a)),part(d,[(0,0),(1.2,0),(0,2.4)],180,up(0,a+180)),wed(d,10,60,.5,1)])
    _p(f'int_{a}',lambda d,C=C:[C(d),wed(d,10,190,-1,4),slab(d,.5,3)],op='intersect')
    _p(f'then_{a}',lambda d,C=C:[C(d),wed(d,10,60,1,4),wed(d,100,150,-1,1.5)],op='subtract',then=lambda d,n:S(d,n,wed(d,40,120,1.2,1.4)))
    _p(f'back_{a}',lambda d,C=C:[C(d),wed(d,10,60,1,4)],op='subtract',then=lambda d,n,a=a:U(d,n,tip(d,a+20,0,1.2,2.4)))
    _p(f'truncw_{a}',lambda d,a=a:[fr(d,a,0,1.2,.6,1.2),wed(d,10,60,.3,.8),wed(d,30,150,.6,3)],op='subtract')
    _p(f'truncu_{a}',lambda d,a=a:[fr(d,a,0,1.2,.6,1.2),fr(d,20,1.2,.6,.3,.6),wed(d,10,60,.3,1.5)])
