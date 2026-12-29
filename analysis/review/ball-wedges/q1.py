from lib import *
from n1 import col,con,az,K
from itertools import permutations
import random
scenes={}
def perm(name,mk,op='union',then=None,limit=24):
    k=len(mk(Doc()))
    for o in [o for o in permutations(range(k)) if op!='subtract' or o[0]==0][:limit]:
        def g(o=o):
            d=Doc(); ms=mk(d); ms=[ms[i] for i in o]
            n=S(d,ms[0],*ms[1:]) if op=='subtract' else d.insert(getattr(Node,op)(ms))
            if then: n=then(d,n)
            return sig(d,n,names=True)
        scenes[f"{name}@{''.join(map(str,o))}"]=g
def ball(d,r=1.,c=(0,0,0),a=0):  # sphere: revolve a half disc is not in lib, see arc below
    raise NotImplementedError
T=lambda d,s=0,c=(0,0,0),R=1.,r=.3: ring(d,R,r,0,rot(s,c))
far=lambda d:box(d,(9,10),(0,1),(0,1))
rnd=random.Random(5); u=rnd.uniform; q=lambda a,b:round(u(a,b),3)
# a later member closes / opens / misses / is swallowed
for a,b in ((0,0),(0,90),(60,200)):
    perm(f'cone_far_{a}_{b}',lambda d,a=a,b=b:[con(d,a,0,1.2,1.),con(d,b,2,1.,.8),box(d,(-2,0),(1.5,5),(0,2)),far(d)])
    perm(f'cone_in_{a}_{b}',lambda d,a=a,b=b:[con(d,a,0,1.2,1.),con(d,b,2,1.,.8),box(d,(-2,0),(1.5,5),(0,2)),box(d,(.1,.2),(.5,.6),(-.2,-.1))])
    perm(f'cyl_far_{a}_{b}',lambda d,a=a,b=b:[col(d,a,0),col(d,b,2),K(d,-2,1.5,5),far(d)])
    perm(f'apex_{a}_{b}',lambda d,a=a,b=b:[con(d,a,0,1.2,.6),con(d,b,2,.6,0.),box(d,(-2,.0),(1.5,5),(.05,2))])
    perm(f'apexk_{a}_{b}',lambda d,a=a,b=b:[con(d,a,0,1.2,.6),con(d,b,2,.6,0.),box(d,(-2,-.1),(1.,2.6),(.05,2)),box(d,(.2,2),(-1,1),(-.3,.4))])
    perm(f'apexsub_{a}_{b}',lambda d,a=a:[con(d,a,0,1.2,0.,4),box(d,(-2,-.05),(1.5,5),(.05,2)),box(d,(.05,2),(.5,2),(-2,.3)),box(d,(-.4,.3),(3,5),(-.3,.35))],op='subtract')
    perm(f'cone3_{a}_{b}',lambda d,a=a,b=b:[con(d,a,0,1.2,1.),con(d,b,2,1.,.8),con(d,30,4,.8,.6),box(d,(-2,.1),(1.5,5),(.05,2))])
    perm(f'conecube_{a}_{b}',lambda d,a=a,b=b:[con(d,a,0,1.2,1.,ri=.5),con(d,b,2,1.,.8,ri=.5),box(d,(-2,0),(-1,3),(-.1,.2)),box(d,(0,2),(1.,5),(-.15,.25))])
    perm(f'conesubwin_{a}_{b}',lambda d,a=a:[con(d,a,0,1.2,.8,4,ri=.4),box(d,(-2,0),(1,2),(-.1,.2)),box(d,(-2,0),(1.7,3),(-.05,.3)),box(d,(-.2,.15),(-1,5),(0,2))],op='subtract')
# torus
for s in (0,45,90,180):
    perm(f'tor_cap_post_{s}',lambda d,s=s:[T(d,s),box(d,(-3,.8),(-3,3),(-1,1)),box(d,(.9,1.05),(-.2,.2),(-2,2))],op='subtract')
    perm(f'tor_slabs_{s}',lambda d,s=s:[T(d,s),box(d,(-3,.2),(-3,3),(-1,1)),box(d,(.1,3),(-3,-.1),(-1,1)),box(d,(1.1,1.2),(.02,.5),(-1,1))],op='subtract')
    perm(f'tor_far_{s}',lambda d,s=s:[T(d,s),box(d,(-1.6,-.5),(-.45,.35),(-.5,.5)),box(d,(.95,1.08),(-.1,.13),(.2,.42)),far(d)])
    perm(f'tor_top_{s}',lambda d,s=s:[T(d,s),box(d,(-3,3),(-3,3),(.05,1)),box(d,(-.2,3),(-.1,.14),(-1,1)),box(d,(-.3,.2),(-3,0),(-1,1))],op='subtract')
    perm(f'tor_int_{s}',lambda d,s=s:[T(d,s),box(d,(.8,3),(-3,3),(-1,1)),box(d,(0,3),(-.6,2),(-1,1)),box(d,(-2,3),(-2,2),(-.1,.25))],op='intersect')
    perm(f'tor_recap_{s}',lambda d,s=s:[T(d,s),box(d,(-3,.8),(-3,3),(-1,1)),box(d,(1.2,3),(-.1,.1),(-1,1))],op='subtract',then=lambda d,n:S(d,n,box(d,(-3,.95),(-3,3),(-1.2,1.2))))
    perm(f'tor_inblock_{s}',lambda d,s=s:[box(d,(.5,3),(-2,2),(-1,.05)),T(d,s),box(d,(.9,1.),(-.2,.2),(-2,2)),box(d,(1.5,1.7),(1,1.2),(-2,2))],op='subtract')
    perm(f'tor_overhang_{s}',lambda d,s=s:[T(d,s),box(d,(.8,2),(-1,1),(-.5,.5)),box(d,(-.2,.2),(-2,2),(-.1,.1))])
    # nested, and later ops on the finished body
    for nm,then in {'cutagain':lambda d,n:S(d,n,box(d,(-.1,.2),(-3,3),(-1,1))),'unioncol':lambda d,n:U(d,n,box(d,(.2,.5),(-2,2),(-.2,.1))),'halfz':lambda d,n:S(d,n,box(d,(-3,3),(-3,3),(.01,2)))}.items():
        perm(f'tor_then_{nm}_{s}',lambda d,s=s:[T(d,s),box(d,(-1.6,-.5),(-.45,.35),(-.5,.5)),box(d,(.95,1.08),(-.1,.13),(.2,.42))],then=then)
for a,b in ((0,90),(180,60)):
  for nm,mk in {'cyl':lambda d,a=a,b=b:[col(d,a,0),col(d,b,2),K(d,-2,1.5,5)],'cone':lambda d,a=a,b=b:[con(d,a,0,1.2,1.),con(d,b,2,1.,.8),box(d,(-2,0),(1.5,5),(0,2))]}.items():
    for tn,then in {'fill':lambda d,n:U(d,n,col(d,17,4)),'cut':lambda d,n:S(d,n,box(d,(.2,2),(1,3),(-.3,.2))),'thru':lambda d,n:S(d,n,box(d,(-.3,.2),(-1,6),(-.2,.15))),'int':lambda d,n:X(d,n,box(d,(-3,.4),(.5,3.5),(-3,3)))}.items():
        perm(f'{nm}_then_{tn}_{a}_{b}',mk,then=then)
