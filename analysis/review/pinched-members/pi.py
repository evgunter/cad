# halves pinched by a split, united, met and cut again, in every order; each order's names at their places
from sp import *
from n1 import where
from itertools import permutations
import q1,sp
scenes=q1.scenes; scenes.clear()
def tilt(a,r=.6,z=0,lean=.3,x=0.,y=0.):   # a plane through the rim's tangent at azimuth a, leaning in
    s,c=math.sin(a),math.cos(a); sp_,cp=math.sin(lean),math.cos(lean); return ((x+r*c,y+r*s,z),(c*cp,s*cp,sp_))
def pin(d,a=.4,port=0,z=0,lean=.3,body=None,r=.6,x=0.,y=0.):
    b=(body or BOD['bore'])(d); o,n=tilt(a,r,z,lean,x,y); return d.output(spl(d,b,o,n),port)
P=(.6*math.cos(.4),.6*math.sin(.4))
def bx(d,c,h): return box(d,(c[0]-h[0],c[0]+h[0]),(c[1]-h[1],c[1]+h[1]),(c[2]-h[2],c[2]+h[2]))
OTH={'far':lambda d:bx(d,(6,0,0),(.5,.5,.5)),'side':lambda d:bx(d,(-2,0,1),(.4,.5,.3)),'side2':lambda d:bx(d,(0,-2,1),(.5,.4,.3)),'side3':lambda d:bx(d,(0,2,.9),(.45,.4,.3)),
 'plate':lambda d:box(d,(-3,3),(-3,3),(2,2.5)),'plug':lambda d:bx(d,(P[0],P[1],0),(.2,.15,.1)),'plugv':lambda d:box(d,(P[0],P[0]+.3),(P[1],P[1]+.3),(-.3,.2)),
 'edge':lambda d:box(d,(P[0],P[0]+.3),(P[1]-.2,P[1]+.3),(-.3,.2)),'face':lambda d:box(d,(P[0]-.3,P[0]+.3),(P[1]-.2,P[1]+.3),(-.4,0)),'under':lambda d:box(d,(-3,3),(-3,3),(-.5,0)),
 'swallow':lambda d:box(d,(P[0]+.02,3),(-3,3),(-1,3)),'half':lambda d:box(d,(P[0]-.2,3),(P[1],3),(-1,1)),'near':lambda d:box(d,(P[0]+1e-3,P[0]+.3),(P[1]+1e-3,P[1]+.3),(-.3,.2)),'rod':lambda d:zc(d,.3),'plugrod':lambda d:zc(d,.6,z=-.5,h=3)}
def perm(name,mk,op='union',lim=24,then=None):
    k=len(mk(Doc()))
    for o in [o for o in permutations(range(k)) if op!='subtract' or o[0]==0][:lim]:
        def g(o=o):
            d=Doc(); ms=mk(d); ms=[ms[i] for i in o]
            n=S(d,ms[0],*ms[1:]) if op=='subtract' else d.insert(getattr(Node,op)(ms))
            if then: n=then(d,n)
            w,e=where(d,n)
            if e: return {'ERR':e[-420:]}
            r=sig(d,n,vol=False); return {'n':w,'fev':r['fev'],'ties':r['ties'],'ok':r['ok'],'wt':r['wt'],'nh':r['nh']}
        scenes[f"{name}@{''.join(map(str,o))}"]=g
for p in (0,1):
    for a in OTH: perm(f'u2_{p}_{a}',lambda d,p=p,a=a:[pin(d,port=p),OTH[a](d)])
    for a,b in (('side','side2'),('plug','side'),('plugv','side'),('edge','far'),('face','side'),('under','plate'),('swallow','side'),('half','side2'),('near','side'),('rod','plate'),('plugrod','side')):
        perm(f'u3_{p}_{a}_{b}',lambda d,p=p,a=a,b=b:[pin(d,port=p),OTH[a](d),OTH[b](d)])
        perm(f's3_{p}_{a}_{b}',lambda d,p=p,a=a,b=b:[pin(d,port=p),OTH[a](d),OTH[b](d)],op='subtract')
    perm(f'u4_{p}',lambda d,p=p:[pin(d,port=p),OTH['side'](d),OTH['side2'](d),OTH['plug'](d)])
    perm(f'u4b_{p}',lambda d,p=p:[pin(d,port=p),OTH['side'](d),OTH['side3'](d),OTH['far'](d)])
    perm(f'i3_{p}',lambda d,p=p:[pin(d,port=p),box(d,(-1.7,1.7),(-3,3),(-1,1.5)),box(d,(-3,3),(-1.5,1.8),(-1,3))],op='intersect')
    perm(f'i4_{p}',lambda d,p=p:[pin(d,port=p),box(d,(-1.7,1.7),(-3,3),(-1,1.5)),box(d,(-3,3),(-1.5,1.8),(-1,3)),box(d,(-1.2,3),(-3,3),(-1,3))],op='intersect')
    perm(f'i3p_{p}',lambda d,p=p:[pin(d,port=p),box(d,(P[0],3),(-3,3),(-1,1.5)),box(d,(-3,3),(-1.5,1.8),(-1,3))],op='intersect')
# two pinches: a plane that touches both rims of a bore, two bores touched by one plane, two halves
two=lambda d:S(d,B(d),zc(d,.6,-.9),zc(d,.4,.9))
def both(d,port):   # plane tangent to both bores' lower rims from outside, leaning
    b=two(d); dx=1.8; al=math.asin((.6-.4)/dx); n0=(math.sin(al)*0+ -(.6-.4)/dx*-1,math.sqrt(1-((.6-.4)/dx)**2)); n=(-(.4-.6)/dx,n0[1]); o=(-.9+.6*n[0],.6*n[1],0); L_=.3
    return d.output(spl(d,b,o,(n[0]*math.cos(L_),n[1]*math.cos(L_),math.sin(L_))),port)
for p in (0,1):
    perm(f'two_{p}',lambda d,p=p:[both(d,p),OTH['side2'](d),OTH['far'](d)]); perm(f'twos_{p}',lambda d,p=p:[both(d,p),OTH['side2'](d),bx(d,(0,-1.9,1.8),(.2,.4,.4))],op='subtract')
    perm(f'pair_{p}',lambda d,p=p:[pin(d,port=p),placed(d,pin(d,port=p),slid(0,8,0)),OTH['far'](d)])
    perm(f'onept_{p}',lambda d,p=p:[pin(d,port=p),placed(d,pin(d,port=p),axes_at((2*P[0],2*P[1],0),(-1,0,0),(0,-1,0))),OTH['side'](d)])
    perm(f'mirz_{p}',lambda d,p=p:[pin(d,port=p),placed(d,pin(d,port=p),axes_at((0,0,0),(1,0,0),(0,-1,0))),OTH['side'](d)])
    perm(f'inner_{p}',lambda d,p=p:[U(d,pin(d,port=p),OTH['side'](d)),OTH['side2'](d),OTH['far'](d)])
    perm(f'copy_{p}',lambda d,p=p:[placed(d,U(d,pin(d,port=p),OTH['side'](d)),axes_at((0,0,5),(.6,.8,0),(-.8,.6,0))),OTH['side2'](d),OTH['far'](d)])
    perm(f'halves_{p}',lambda d,p=p:(lambda x:[d.output(x,0),d.output(x,1),OTH['side'](d)])(spl(d,BOD['bore'](d),*tilt(.4))))
    perm(f'thencut_{p}',lambda d,p=p:[pin(d,port=p),OTH['side'](d),OTH['side2'](d)],then=lambda d,n:S(d,n,bx(d,(-2,0,1.2),(.2,.2,.4)),bx(d,(0,-2,1),(.1,.6,.1))))
    perm(f'thensplit_{p}',lambda d,p=p:[pin(d,port=p),OTH['side'](d),OTH['side2'](d)],then=lambda d,n,p=p:U(d,d.output(spl(d,n,(0,0,1.),(.1,.2,1)),1),OTH['far'](d)))
# solids that touch at one point, two, three and four
oc=lambda d,s,h=1.:box(d,*[(0,h) if q>0 else (-h,0) for q in s])
TIP=lambda d,ax,s,h=1.:None
def pyr(d,ax,s):   # a wedge-tipped block reaching the origin in one point: a cube on its corner
    k=1/math.sqrt(3); u=(1/math.sqrt(2),-1/math.sqrt(2),0); 
    f={'z':((0,0,0),),}; return None
perm('oct2',lambda d:[oc(d,(1,1,1)),oc(d,(-1,-1,-1)),OTH['far'](d)]); perm('oct2n',lambda d:[U(d,oc(d,(1,1,1)),oc(d,(-1,-1,-1))),bx(d,(1,.5,.5),(.3,.2,.2)),OTH['far'](d)])
perm('oct2s',lambda d:[U(d,oc(d,(1,1,1)),oc(d,(-1,-1,-1))),bx(d,(1,.5,.5),(.3,.2,.2)),bx(d,(-1,-.5,-.5),(.3,.2,.2))],op='subtract')
def cornerat(d,t,v,h=.8):   # a cube whose corner stands at the origin, its diagonal along v
    n=tuple(c/math.sqrt(sum(x*x for x in v)) for c in v); a=(1,0,0) if abs(n[0])<.8 else (0,1,0); q=lambda x,y:(x[1]*y[2]-x[2]*y[1],x[2]*y[0]-x[0]*y[2],x[0]*y[1]-x[1]*y[0]); un=lambda x:tuple(c/math.sqrt(sum(z*z for z in x)) for c in x)
    p=un(q(n,a)); r=q(n,p); s3,s23=1/math.sqrt(3),math.sqrt(2/3); e=[tuple(n[i]*s3+s23*(p[i]*math.cos(t+w)+r[i]*math.sin(t+w)) for i in range(3)) for w in (0,2*math.pi/3)]
    b=d.insert(Node.extrude(d.insert(Node.polygon([(L(0),L(0)),(L(h),L(0)),(L(h),L(h)),(L(0),L(h))])),L(h))); return placed(d,b,axes_at((0,0,0),e[0],e[1]))
V=[(0,0,1),(0,0,-1),(1,0,0),(-1,0,0),(0,1,0)]
for k in (2,3,4):
    tips=lambda d,k=k:[cornerat(d,.3*i,V[i]) for i in range(k)]
    perm(f'tips{k}',tips,lim=24); perm(f'tips{k}n',lambda d,tips=tips:[U(d,*tips(d)),bx(d,(.9,0,.9),(.1,.1,.1)),OTH['far'](d)])
    perm(f'tips{k}s',lambda d,tips=tips:[U(d,*tips(d)),bx(d,(0,0,1.3),(.3,.3,.3)),bx(d,(0,0,-1.3),(.3,.3,.3))],op='subtract')
    perm(f'tips{k}b',lambda d,tips=tips:[box(d,(-2,2),(-2,2),(-2,2)),U(d,*tips(d)),bx(d,(2,0,0),(.2,.2,.2))],op='subtract')
    perm(f'tips{k}i',lambda d,tips=tips:[U(d,*tips(d)),box(d,(-1,1),(-1,1),(-1,1)),box(d,(-.9,.9),(-1.2,1.2),(-1.1,1.1))],op='intersect')
# the tools of one cut that meet at a point, and the two pockets of the new row
perm('pock',lambda d:[B(d),oc(d,(1,1,1),.7) if 0 else box(d,(0,.5),(0,.5),(.5,1)),box(d,(-.5,0),(-.5,0),(0,.5))],op='subtract')
dia=lambda d,y0,h:placed(d,d.insert(Node.extrude(d.insert(Node.polygon([(L(2),L(0)),(L(4),L(2)),(L(2),L(4)),(L(0),L(2))])),L(h))),axes_at((0,y0,0),(0,0,1),(1,0,0)))
bk=lambda d:box(d,(0,4),(0,3),(0,4))
perm('row',lambda d:[bk(d),dia(d,1,2),dia(d,.5,.5)],op='subtract'); perm('rowseq',lambda d:[S(d,bk(d),dia(d,1,2)),dia(d,.5,.5)],op='subtract'); perm('rowone',lambda d:[bk(d),dia(d,.5,2.5)],op='subtract'); perm('rowfused',lambda d:[bk(d),U(d,dia(d,1,2),dia(d,.5,.5))],op='subtract')
def pat(d,p,step,n=2):
    b=pin(d,port=p); return d.linear_pattern(n,b,d.world,[('y',L(step))])
for p in (0,1):
    perm(f'pat_{p}',lambda d,p=p:(lambda f:[f[0],f[1],OTH['side'](d)])(pat(d,p,8)))
    perm(f'patt_{p}',lambda d,p=p:(lambda f:[f[0],f[1],OTH['side'](d)])(pat(d,p,4)))
    perm(f'pato_{p}',lambda d,p=p:(lambda f:[f[0],f[1],f[2]])(pat(d,p,3.5,3)))
