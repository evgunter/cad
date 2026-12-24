from lib import *
from s1 import B1,B2,B3
scenes={}
def sc(name,f,**k):
    def g():
        d=Doc(); return sig(d,f(d),**k)
    scenes[name]=g
def bo(x,y,z): return lambda d:box(d,x,y,z)
# ring tangent to / ending on a wall or edge
for s in (0,30,90,180):
    r=lambda d,s=s:ring(d,seam=s)
    sc(f'tan_out_s{s}',lambda d,r=r:U(d,r(d),box(d,(1.3,2),(-1,1),(-1,1))))
    sc(f'tan_top_s{s}',lambda d,r=r:U(d,r(d),box(d,(-2,2),(-2,2),(.3,1))))
    sc(f'tan_topbox_s{s}',lambda d,r=r:U(d,r(d),box(d,(.5,2),(-.4,.4),(.3,1))))
    sc(f'cut_mid_s{s}',lambda d,r=r:U(d,r(d),box(d,(.5,1.7),(-.4,.3),(0,1))))
    sc(f'cut_edge_s{s}',lambda d,r=r:U(d,r(d),box(d,(.6,1),(-.4,.3),(-1,.0))))
    sc(f'sunk_s{s}',lambda d,r=r:U(d,r(d),box(d,(0,3),(-3,3),(-1,.1))))
    sc(f'sunkside_s{s}',lambda d,r=r:U(d,r(d),box(d,(1.,3),(-3,3),(-1,1))))
    sc(f'subside_s{s}',lambda d,r=r:S(d,r(d),box(d,(1.,3),(-3,3),(-1,1))))
    sc(f'inner_s{s}',lambda d,r=r:S(d,r(d),box(d,(-3,.8),(-3,3),(-1,1))))
    sc(f'2touch_s{s}',lambda d,r=r:S(d,r(d),box(d,(.5,2),(-.3,0),(0,1)),box(d,(.5,2),(0,.3),(-1,0))))
    sc(f'2touchpt_s{s}',lambda d,r=r:S(d,r(d),box(d,(.5,2),(-.3,0),(.1,1)),box(d,(.5,2),(0,.3),(-.4,.1))))
    sc(f'corner_s{s}',lambda d,r=r:U(d,r(d),box(d,(1.,2),(0,1),(0,1))))
    sc(f'cornersub_s{s}',lambda d,r=r:S(d,r(d),box(d,(1.,2),(0,1),(0,1))))
    sc(f'2rings_s{s}',lambda d,r=r:U(d,r(d),ring(d,1.,.3,0,axes_at((1.2,0,0),(0,0,1),(1,0,0)))))
    sc(f'rod_s{s}',lambda d,r=r:U(d,r(d),cyl(d,.2,2.,slid(1,0,-1))))
    sc(f'bore_s{s}',lambda d,r=r:S(d,r(d),cyl(d,.12,2.,slid(1,0,-1))))
    sc(f'bore_blk_s{s}',lambda d,r=r:U(d,S(d,r(d),cyl(d,.12,2.,slid(1,0,-1))),box(d,**B1)))
    sc(f'halves_s{s}',lambda d,r=r:(lambda q,h:U(d,S(d,q,h),X(d,q,h)))(r(d),box(d,**B1)))
    sc(f'halves2_s{s}',lambda d,r=r:(lambda q,h:U(d,S(d,q,h),X(d,q,h)))(r(d),box(d,(-2,2),(-2,0),(-1,1))))
    sc(f'halvesplug_s{s}',lambda d,r=r:(lambda q,h:U(d,X(d,q,h),S(d,q,h),box(d,**B1)))(r(d),box(d,(.95,1.08),(-.1,.13),(.1,.42))))
    sc(f'hollow_s{s}',lambda d,s=s:U(d,ring(d,seam=s,wall=.1),box(d,**B1)))
    sc(f'hollowsub_s{s}',lambda d,s=s:S(d,ring(d,seam=s,wall=.1),box(d,**B1)))
    sc(f'hollow3_s{s}',lambda d,s=s:S(d,ring(d,seam=s,wall=.1),box(d,**B1),box(d,**B2),box(d,**B3)))
    # fold of several, orders
    for i,p in enumerate([(0,1,2,3),(3,2,1,0),(1,2,3,0),(2,0,3,1)]):
        sc(f'fold_s{s}_{i}',lambda d,r=r,p=p:(lambda q:U(d,*[q[j] for j in p]))([r(d),box(d,**B1),box(d,**B2),box(d,**B3)]))
