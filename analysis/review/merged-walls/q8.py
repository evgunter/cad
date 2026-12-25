# cones opened by wedges through the axis, so that their seams go, then cut again inside the one face
from q6 import *
from q2 import ball
import q1
scenes=q1.scenes; scenes.clear()
def one(n,f):
    def g():
        d=Doc(); return sig(d,f(d))
    scenes[n]=g
F={'win':lambda d,x:S(d,x,wed(d,85,95,1.4,1.6)),'winlong':lambda d,x:S(d,x,wed(d,60,140,.8,1.)),'lug':lambda d,x:U(d,x,wed(d,85,95,1.4,1.6)),'pin':lambda d,x:S(d,x,cyl(d,.1,4,axes_at((0,1.5,0),(0,1,0),(0,0,1)))),'ball':lambda d,x:S(d,x,ball(d,.25,(1.,1.5,0))),'level':lambda d,x:S(d,x,slab(d,1.,1.3)),'top':lambda d,x:X(d,x,slab(d,-1,1.5)),'half':lambda d,x:S(d,x,wed(d,90,270,-1,9)),'cross':lambda d,x:S(d,x,wed(d,80,280,1.9,2.1))}
for ri in (0,.4):
  for a in (0,85,90,200):
    B0={'one':lambda d,a=a,ri=ri:S(d,con(d,a,0,1.2,.8,4,ri=ri),wed(d,200,250,-1,9)),
        'onepart':lambda d,a=a,ri=ri:S(d,con(d,a,0,1.2,.8,4,ri=ri),wed(d,200,250,1,9)),
        'two':lambda d,a=a,ri=ri:S(d,U(d,con(d,a,0,1.2,1.,ri=ri),con(d,90,2,1.,.8,ri=ri)),wed(d,200,250,-1,9)),
        'twoin':lambda d,a=a,ri=ri:S(d,U(d,con(d,a,0,1.2,1.,ri=ri),con(d,90,2,1.,.8,ri=ri)),wed(d,200,250,.5,3)),
        'union':lambda d,a=a,ri=ri:U(d,con(d,a,0,1.2,1.,ri=ri),con(d,90,2,1.,.8,ri=ri),wed(d,200,250,.5,3))}
    for bn,b in B0.items():
        one(f'{bn}_{ri}_{a}',b)
        for fn,f in F.items(): one(f'{bn}_{ri}_{a}_{fn}',lambda d,b=b,f=f:f(d,b(d)))
