from q1 import *
from q1 import perm as _p
import q1
scenes=q1.scenes; scenes.clear()
def ball(d,r=1.,c=(0,0,0),a=0):
    p=d.insert(Node.profile(Open.at((0*m,-r*m)).arc_to(Center(c=(0*m,0*m),winding=ArcSweep.Ccw,p=(0*m,r*m))).line_to(Start)))
    b=d.insert(Node.revolve(p,Pose2Def.moved('y'),Formula.turn_over(1)))
    return placed(d,d.output(b,0),axes_at(c,az(a),(0,1,0)))
def bar(d,n=2,ph=0,r=1.,h=2,y=0,split=True):   # extruded circle in n arcs, axis y
    c=circle_split((L(0),L(0)),L(r),n,Formula.angle_in(ph,deg)) if n!=2 else circle((L(0),L(0)),L(r))
    b=d.insert(Node.extrude(d.insert(Node.profile(c)),L(h)))
    return placed(d,b,axes_at((0,y,0),(0,0,1),(1,0,0)))
for n in (2,3,5):
    _p(f'arcs{n}_post',lambda d,n=n:[bar(d,n),bar(d,n,y=2),box(d,(-2,-.4),(1.5,5),(-.2,.3))])
    _p(f'arcs{n}_sub',lambda d,n=n:[bar(d,n,h=4),box(d,(-2,-.4),(1.5,5),(-.2,.3)),box(d,(-2,-.4),(-1,1),(-.2,.3)),box(d,(.2,2),(1,2),(-3,3))],op='subtract')
    _p(f'arcs{n}_win',lambda d,n=n:[bar(d,n,h=4),box(d,(-2,-.4),(1.5,2.5),(-.2,.3)),box(d,(.3,2),(1,2),(-.3,.4))],op='subtract')
    _p(f'arcs{n}_int',lambda d,n=n:[bar(d,n,h=4),box(d,(-2,.4),(1.5,5),(-2,.3)),box(d,(-2,2),(-1,3),(-2,2))],op='intersect')
    _p(f'arcs{n}_open_then_close',lambda d,n=n:[bar(d,n),box(d,(-.3,2),(-1,5),(-.2,.3))],op='subtract',then=lambda d,x,n=n:U(d,x,bar(d,n)))
    _p(f'arcs{n}_bore',lambda d,n=n:[box(d,(-2,2),(.2,1.8),(-2,2)),bar(d,n),box(d,(0,3),(-1,3),(-.2,.3)),box(d,(-.3,.3),(-1,3),(-3,0))],op='subtract')

for a in (0,90,200):
    _p(f'ball_wedge_{a}',lambda d,a=a:[ball(d,1.,a=a),box(d,(-2,-.2),(-2,2),(-.1,.2)),box(d,(.3,2),(-.3,.2),(-2,2)),box(d,(-.2,.2),(.5,2),(-2,2))],op='subtract')
    _p(f'ball_col_{a}',lambda d,a=a:[ball(d,1.,a=a),col(d,a,0,2,0,.6),box(d,(-2,0),(-.2,1.5),(-.1,.2))])
    _p(f'ball_int_{a}',lambda d,a=a:[ball(d,1.,a=a),box(d,(-2,.4),(-2,2),(-2,.3)),box(d,(-2,2),(-.6,.5),(-2,2))],op='intersect')
