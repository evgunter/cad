from lib import *
from n1 import col,con,az,R,W1,W2,K
from s2 import splitter
import random
scenes={}
def sc(name,f,**k):
    def g():
        d=Doc(); return sig(d,f(d),**k)
    scenes[name]=g
def sp(name,mk,a,b,c):
    for port in (0,1):
        def g(port=port):
            d=Doc(); n=splitter(d,mk(d),a,b,c); return sig(d,n,port=port)
        scenes[f'{name}_p{port}']=g
r2=math.sqrt(.5)
# collars cut twice / thrice, by subtract chain and by split of a cut
for a,b in ((0,90),(90,0),(200,10),(0,0)):
    st=lambda d,a=a,b=b:U(d,col(d,a,0),col(d,b,2))
    sc(f'twice_{a}_{b}',lambda d,st=st:S(d,S(d,st(d),K(d,-2,1.5,5)),K(d,2,-1,2.5)))
    sc(f'twicesame_{a}_{b}',lambda d,st=st:S(d,S(d,st(d),K(d,-2,1.5,5)),K(d,-2,-1,2.5,.5,.8)))
    sc(f'refill_{a}_{b}',lambda d,st=st:(lambda s:U(d,S(d,s,K(d,-2,1.5,5)),X(d,s,K(d,-2,1.5,5))))(st(d)))
    sc(f'cutunion_{a}_{b}',lambda d,st=st:U(d,S(d,st(d),K(d,-2,1.5,5)),K(d,2,1.5,5)))
    sc(f'mid3_{a}_{b}',lambda d,a=a,b=b:S(d,U(d,U(d,col(d,a,0),col(d,b,2)),col(d,45,4)),K(d,-2,1.5,4.5)))
    sc(f'filletish_{a}_{b}',lambda d,st=st:X(d,st(d),box(d,(-.8,.7),(-1,6),(-2,2))))
    sp(f'spcut_{a}_{b}',lambda d,st=st:S(d,st(d),K(d,-2,1.5,5)),(0,2.2,0),(r2,-r2,0),(0,0,1))
    sp(f'splow_{a}_{b}',lambda d,st=st:st(d),(0,1.7,0),(1,0,0),(0,0,1))
    sp(f'spsteep_{a}_{b}',lambda d,st=st:st(d),(.1,2.,0),(.2,.9797958971132712,0),(0,0,1))
    sc(f'tubecut_{a}_{b}',lambda d,a=a,b=b:S(d,S(d,U(d,col(d,a,0,2,.6),col(d,b,2,2,.6)),K(d,-2,1.5,5)),K(d,2,.5,2.5)))
    sc(f'crossbore_{a}_{b}',lambda d,st=st:S(d,S(d,st(d),K(d,-2,1.5,5)),cyl(d,.3,4,axes_at((0,2,-2),(1,0,0),(0,1,0)))))
# rings: flat cuts, and near a rim
for s in (0,15,90,180):
    fl=lambda d,s,x,X_=3:box(d,(-3,x),(-X_,X_),(-1,1))
    sc(f'flat2_s{s}',lambda d,s=s:S(d,S(d,R(d,s),fl(d,s,.8)),box(d,(0,3),(-.1,.12),(.05,1))))
    sc(f'flatback_s{s}',lambda d,s=s:(lambda r,b:U(d,S(d,r,b),X(d,r,b)))(R(d,s),fl(d,s,.8)))
    sc(f'flathollow_s{s}',lambda d,s=s:S(d,ring(d,seam=s,wall=.1),fl(d,s,.9)))
    sc(f'flattilt_s{s}',lambda d,s=s:S(d,R(d,s),box(d,(-4,0),(-3,3),(-3,3),axes_at((.85,0,0),(.98,.0,.19899748742132398),(0,1,0)))))
    sc(f'flat_u_s{s}',lambda d,s=s:U(d,S(d,R(d,s),fl(d,s,.8)),box(d,(.4,.8),(-1.4,1.4),(-.5,.5))))
    sc(f'flat_uover_s{s}',lambda d,s=s:U(d,S(d,R(d,s),fl(d,s,.8)),box(d,(.4,.9),(-1.4,1.4),(-.5,.5))))
    sp(f'spflat_s{s}',lambda d,s=s:X(d,R(d,s),box(d,(.7,3),(-3,3),(-1,1))),(0,0,.05),(1,0,0),(0,1,0))
# mug: handle near the rim, over it, near the floor, two handles, solid cup
C=lambda d:cyl(d,.04,.09)
H=lambda d,z,s=0,a=0.,R_=.025,r=.005:ring(d,R_,r,0,axes_at((.04*math.cos(a),.04*math.sin(a),z),(math.cos(a)*(1 if s==0 else -1),math.sin(a)*(1 if s==0 else -1),0),(0,0,1 if s==0 else -1)))
for s in (0,1):
    sc(f'mug_rim_s{s}',lambda d,s=s:U(d,C(d),H(d,.062,s)))
    sc(f'mug_over_s{s}',lambda d,s=s:U(d,C(d),H(d,.08,s)))
    sc(f'mug_2_s{s}',lambda d,s=s:U(d,C(d),H(d,.045,s),H(d,.045,s,math.pi)))
    sc(f'mug_revcup_s{s}',lambda d,s=s:U(d,rev(d,[(0,0),(.04,0),(.04,.09),(0,.09)],axes_at((0,0,0),(1,0,0),(0,0,1))),H(d,.045,s)))
    sc(f'mug_small_s{s}',lambda d,s=s:U(d,C(d),H(d,.045,s,0.,.012,.003)))
# slits and touches along a curved wall (struts on a cylinder)
for a in (0,90,180):
    sc(f'edgeon_{a}',lambda d,a=a:U(d,col(d,a,0),box(d,(0,1),(.4,1.5),(0,1),axes_at((1,0,0),(r2,0,r2),(0,1,0)))))
    sc(f'flushkey_{a}',lambda d,a=a:U(d,S(d,col(d,a,0),box(d,(.5,2),(-1,3),(-.2,.2))),X(d,col(d,a,0),box(d,(.5,2),(-1,1),(-.2,.2)))))
    sc(f'ringson_{a}',lambda d,a=a:U(d,col(d,a,0),rev(d,[(1.,0),(1.3,0),(1.3,.5),(1.,.5)],axes_at((0,.7,0),az(a+50),(0,1,0)))))
    sc(f'ringsoncut_{a}',lambda d,a=a:S(d,U(d,col(d,a,0),rev(d,[(1.,0),(1.3,0),(1.3,.5),(1.,.5)],axes_at((0,.7,0),az(a+50),(0,1,0)))),box(d,(-2,-.4),(-1,3),(-.2,.3))))
    sc(f'wedgecut_{a}',lambda d,a=a:S(d,col(d,a,0),poly(d,[(0,-.5),(2,-.5),(2,2.5)],(-2,2))))
    sc(f'2holes_{a}',lambda d,a=a:S(d,col(d,a,0,2,.5),box(d,(.3,2),(.3,.7),(-.2,.3)),box(d,(.3,2),(1.2,1.6),(-.3,.2)),box(d,(-2,-.3),(-1,3),(-.2,.3))))
    sc(f'2holesstk_{a}',lambda d,a=a:S(d,U(d,col(d,a,0),col(d,a+70,2)),box(d,(.3,2),(.3,.7),(-.2,.3)),box(d,(.3,2),(2.2,2.6),(-.3,.2)),box(d,(-2,-.3),(-1,5),(-.2,.3))))
# random: collars and blocks, ring and blocks
def rnd(seed):
    def g():
        q=random.Random(seed); d=Doc(); u=lambda a,b:round(q.uniform(a,b),3)
        if q.random()<.6: b=U(d,col(d,u(0,360),0,2,q.choice([0,0,.55])),col(d,u(0,360),2,2,q.choice([0,.55])))
        else: b=R(d,u(0,360))
        kinds=[]
        for i in range(q.choice([1,2,2,3])):
            x0=u(-1.7,1.2);z0=u(-1.3,.9);y0=u(-1.5,3)
            t=box(d,(x0,x0+u(.3,1.8)),(y0,y0+u(.4,3)),(z0,z0+u(.3,1.6)))
            k=q.choice('SSUX'); kinds.append(k); b={'S':S,'U':U,'X':X}[k](d,b,t)
        r=sig(d,b); r['k']=''.join(kinds); return r
    return g
for i in range(160): scenes[f'rnd_{i}']=rnd(1000+i)
for k in list(scenes):
    if not k.startswith('rnd') : scenes['C'+k if any(k.startswith(t) for t in ('twice','refill','cutunion','mid3','filletish','sp','tubecut','crossbore')) and not k.startswith('spflat') else 'D'+k]=scenes.pop(k)
