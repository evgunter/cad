# three and four slim pyramids tip to tip, so that one point has as many vertices
from pi import *
from pi import perm
import q1
scenes=q1.scenes; scenes.clear()
def wedge(d,h,w,t): b=d.insert(Node.extrude(d.insert(Node.polygon([(L(0),L(0)),(L(h),L(-w)),(L(h),L(w))])),L(t))); return b
def pyr(d,u,v,h=1.,w=.4):   # its tip at the origin, its axis along u
    n=(u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]); o=lambda a,k:tuple(-k*c for c in a)
    return X(d,placed(d,wedge(d,h,w,2.),axes_at(o(n,1.),u,v)),placed(d,wedge(d,h,w,2.),axes_at(tuple(c for c in v),u,n)))
DIR=[((0,0,1),(1,0,0)),((0,0,-1),(1,0,0)),((1,0,0),(0,1,0)),((-1,0,0),(0,1,0)),((0,1,0),(0,0,1))]
T3=[((0,0,1),(.6,.8,0)),((.8,0,-.6),(0,1,0)),((-.8,0,-.6),(0,1,0)),((0,1,0),(.8,0,.6))]   # off the axes
for tag,D_ in (('',DIR),('t',T3)):
  for k in (2,3,4):
    ps=lambda d,k=k,D_=D_:[pyr(d,*D_[i]) for i in range(k)]; nst=lambda d,ps=ps:U(d,*ps(d))
    far=lambda d:bx(d,(5,5,0),(.3,.3,.3)); on=lambda d:bx(d,(.1,.05,1),(.15,.12,.2)); on2=lambda d:bx(d,(.9,.02,-.02) if not 0 else 0,(.2,.1,.1))
    perm(f'p{tag}{k}',ps); perm(f'p{tag}{k}far',lambda d,ps=ps,far=far:ps(d)+[far(d)] if len(ps(d))<4 else [ps(d)[0]]) if 0 else None
    perm(f'n{tag}{k}',lambda d,nst=nst,far=far,on=on:[nst(d),far(d),on(d)]); perm(f'n{tag}{k}two',lambda d,nst=nst,on=on,on2=on2:[nst(d),on(d),on2(d)])
    perm(f'n{tag}{k}cut',lambda d,nst=nst,on=on,on2=on2:[nst(d),on(d),on2(d)],op='subtract')
    perm(f'n{tag}{k}eat',lambda d,nst=nst,far=far:[nst(d),box(d,(-.6,.6),(-.6,.6),(.05,1.2)),far(d)])      # swallows all but the tip of one
    perm(f'n{tag}{k}gone',lambda d,nst=nst,far=far:[nst(d),box(d,(-.6,.6),(-.6,.6),(.05,1.2)),box(d,(.05,1.2),(-.6,.6),(-.5,.5))],op='subtract')
    perm(f'n{tag}{k}meet',lambda d,nst=nst:[nst(d),box(d,(-.8,.8),(-.7,.7),(-.9,.85)),box(d,(-.75,.7),(-2,2),(-2,2))],op='intersect')
    perm(f'n{tag}{k}nest',lambda d,nst=nst,on=on,far=far:[U(d,nst(d),on(d)),far(d),placed(d,U(d,nst(d),on(d)),slid(0,4,0))])
    if k<4: perm(f'n{tag}{k}add',lambda d,nst=nst,far=far,k=k,D_=D_:[nst(d),pyr(d,*D_[k]),far(d)])
    perm(f'n{tag}{k}turn',lambda d,nst=nst,far=far,on=on:[placed(d,U(d,nst(d),on(d)),axes_at((.3,.1,.2),(.6,.8,0),(-.48,.36,.8))),placed(d,far(d),slid(.1,0,0)),placed(d,on(d),axes_at((.3,.1,3.2),(.6,.8,0),(-.48,.36,.8)))])
