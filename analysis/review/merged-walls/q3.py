# later features on merged walls: fillet, chamfer, shell, split, partial revolve
from q2 import *
from q1 import perm as _p
import q1
scenes=q1.scenes; scenes.clear()
def one(name,f,**k):
    def g():
        d=Doc(); return sig(d,f(d),names=True,**k)
    scenes[name]=g
def part(d,pts,deg_,f=None):
    p=d.insert(Node.polygon([(L(a),L(b)) for a,b in pts])); b=d.insert(Node.revolve(p,Pose2Def.moved('y'),Formula.angle_in(deg_,deg)))
    return placed(d,d.output(b,0),f or I())
W=lambda d:box(d,(-2,0),(1.5,2.5),(-.2,.3))
P1=[(.3,0),(1.2,0),(1.,2),(.3,2)]; P2=[(.3,0),(1.,0),(.8,2),(.3,2)]
up=lambda y,a=0:axes_at((0,y,0),az(a),(0,1,0))
for a in (90,180,270):
    for b in (0,30,90):
        _p(f'part_{a}_{b}',lambda d,a=a,b=b:[part(d,P1,a),part(d,P2,a,up(2,b)),part(d,[(.3,0),(.8,0),(.6,2),(.3,2)],a,up(4,b))],limit=6)
        _p(f'parts_{a}_{b}',lambda d,a=a,b=b:[part(d,P1,a),part(d,P1,a,up(0,a)),part(d,P1,360-a-b if 360-a-b>5 else 40,up(0,2*a-0))],limit=6)
pose=lambda n,o:None
from pncad import *
def split(d,b,o,n,u):
    from placing import moves
    fr=d.insert(Node.datum(d.world,Placed.unmated(moves(d,axes_at(o,n,u))))); return d.insert(Node.split(b,RoleRead(fr,'xy')))
S0=[('col',lambda d:U(d,col(d,0,0),col(d,90,2),K(d,-2,1.5,5))),('cone',lambda d:U(d,con(d,0,0,1.2,1.),con(d,90,2,1.,.8),W(d))),('conew',lambda d:S(d,con(d,0,0,1.2,.8,4,ri=.3),W(d))),('colw',lambda d:S(d,col(d,0,0,4,.3),W(d))),('tor',lambda d:S(d,ring(d),box(d,(.6,1.4),(-.1,.15),(-1,1)))),('torz',lambda d:S(d,ring(d),box(d,(1.1,1.4),(-.1,.15),(-.1,1)))),('cap',lambda d:S(d,ring(d),box(d,(-3,.8),(-3,3),(-1,1))))]
for nm,b in S0:
    for i,(o,n,u) in enumerate([((.1,0,0),(1,0,0),(0,1,0)),((0,0,.05),(0,0,1),(1,0,0)),((0,1.7,0),(0,1,0),(1,0,0)),((0,.03,0),(0,1,0),(0,0,1)),((.1,1.7,.1),(.6,.8,0),(0,0,1)),((.9,0,0),(1,0,0),(0,1,0))]):
        for port in (0,1):
            one(f'split_{nm}_{i}_{port}',lambda d,b=b,o=o,n=n,u=u:split(d,b(d),o,u,(n[1]*u[2]-n[2]*u[1],n[2]*u[0]-n[0]*u[2],n[0]*u[1]-n[1]*u[0])),port=port)
