from lib import *
import math
scenes={}
def sc(name,f,**k):
    def g():
        d=Doc(); return sig(d,f(d),**k)
    scenes[name]=g
def az(a): 
    a=math.radians(a); return (round(math.cos(a),15)+0.,0.,round(math.sin(a),15)+0.)
def cone(d,a,r0,r1,y0=0,h=2): return rev(d,[(0,0),(r0,0),(r1,h),(0,h)],axes_at((0,y0,0),az(a),(0,1,0)))
def apex(d,a): return rev(d,[(0,0),(1,0),(0,2)],axes_at((0,0,0),az(a),(0,1,0)))
SL=lambda d:box(d,(-2,-.3),(1.5,5),(-.2,.3))
for a,b in ((0,0),(90,0),(180,0),(0,180)):
    # one cone cut in two collars and reunited: r 1.2 -> 1.0 -> .8
    st=lambda d,a=a,b=b:U(d,cone(d,a,1.2,1.0),cone(d,b,1.0,.8,2.))
    sc(f'cst_{a}_{b}',st)
    sc(f'cslotup_{a}_{b}',lambda d,st=st:S(d,st(d),SL(d)))
    sc(f'cbossup_{a}_{b}',lambda d,st=st:U(d,st(d),box(d,(-2,-.3),(1.5,5),(-.2,.3))))
    sc(f'cboss3_{a}_{b}',lambda d,a=a,b=b:U(d,cone(d,a,1.2,1.0),cone(d,b,1.0,.8,2.),box(d,(-2,-.3),(1.5,5),(-.2,.3))))
for a in (0,90,180):
    c=lambda d,a=a:cone(d,a,1.2,.8)
    sc(f'cone_slot_{a}',lambda d,c=c:S(d,c(d),SL(d)))
    sc(f'cone_boss_{a}',lambda d,c=c:U(d,c(d),box(d,(-2,-.3),(-1,5),(-.2,.3))))
    sc(f'cone_drillslot_{a}',lambda d,c=c:S(d,c(d),box(d,(.3,2),(.5,.9),(-.2,.3)),box(d,(-2,-.3),(-1,5),(-.2,.3))))
    sc(f'cone_drillboss_{a}',lambda d,c=c:U(d,S(d,c(d),box(d,(.3,2),(.5,.9),(-.2,.3))),box(d,(-2,-.3),(-1,5),(-.2,.3))))
    sc(f'apex_boss_{a}',lambda d,a=a:U(d,apex(d,a),box(d,(-2,-.1),(-1,5),(-.2,.3))))
    sc(f'apex_hh_{a}',lambda d,a=a:(lambda q,h:U(d,S(d,q,h),X(d,q,h)))(apex(d,a),box(d,(-2,2),(-1,3),(0,2))))
scenes2={}
Q=lambda d,y0=1.5:box(d,(-2,0),(y0,5),(0,2))
for nm,mk in (('cone',cone),('cyl',lambda d,a,r0,r1,y0=0,h=2:cone(d,a,1.,1.,y0,h))):
  for a,b in ((0,0),(90,0),(0,300),(300,300),(0,135)):
    st=lambda d,a=a,b=b,mk=mk:U(d,mk(d,a,1.2,1.0),mk(d,b,1.0,.8,2.))
    sc(f'q{nm}sub_{a}_{b}',lambda d,st=st:S(d,st(d),Q(d)))
    sc(f'q{nm}uni_{a}_{b}',lambda d,st=st:U(d,st(d),Q(d)))
    sc(f'q{nm}uni3_{a}_{b}',lambda d,a=a,b=b,mk=mk:U(d,mk(d,a,1.2,1.0),mk(d,b,1.0,.8,2.),Q(d)))
    sc(f'q{nm}one_{a}_{b}',lambda d,a=a,mk=mk:U(d,mk(d,a,1.2,1.0),Q(d,.5)))
