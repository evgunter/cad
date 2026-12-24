from lib import *
import math
scenes={}
def sc(name,f,**k):
    def g():
        d=Doc(); return sig(d,f(d),**k)
    scenes[name]=g
# mugs: solid cup, both circle spellings, seam positions, orders
CUPF=lambda:axes_at((-.04,.045,0),(1,0,0),(0,0,1))
def cup(d,w=None):
    b=cyl(d,.04,.09,CUPF())
    if w is None: return b
    return b
for s in (0,60,180,None):
    # None: seam exactly on the cup wall, where the spine meets it
    ang=s if s is not None else 180-math.degrees(2*math.asin(.025/2/.04))/1.0
    for o in (0,1):
        sc(f'mug_s{s}_o{o}',lambda d,ang=ang,o=o:(lambda a,b:U(d,*((a,b) if o==0 else (b,a))))(cup(d),ring(d,.025,.005,ang)))
# one-face walls by revolve (wrap edge), cut in many ways. cylinder r=1 h=2 about y, wrap at +x
W=lambda d,f=None:rev(d,[(0,0),(1,0),(1,2),(0,2)],f)
T=lambda d,f=None:rev(d,[(.6,0),(1,0),(1,2),(.6,2)],f)
for nm,mk in (('cyl',W),('tube',T)):
    for a in (0,90,180):
        f=lambda a=a:axes_at((0,0,0),(math.cos(math.radians(a)) if a!=90 else 0.,0,math.sin(math.radians(a)) if a!=180 else 0.),(0,1,0))
        sc(f'{nm}_slot_a{a}',lambda d,mk=mk,f=f:S(d,mk(d,f()),box(d,(-2,2),(.5,3),(-.2,.3))))
        sc(f'{nm}_slotpx_a{a}',lambda d,mk=mk,f=f:S(d,mk(d,f()),box(d,(.2,2),(-1,3),(-.2,.3))))
        sc(f'{nm}_2slot_a{a}',lambda d,mk=mk,f=f:S(d,mk(d,f()),box(d,(-2,2),(-1,3),(-.2,.3))))
        sc(f'{nm}_notch2_a{a}',lambda d,mk=mk,f=f:S(d,mk(d,f()),box(d,(.2,2),(.5,.9),(-.2,.3)),box(d,(.2,2),(1.3,1.6),(-.2,.3))))
        sc(f'{nm}_hole_then_slot_a{a}',lambda d,mk=mk,f=f:S(d,mk(d,f()),box(d,(.2,2),(.5,.9),(-.2,.3)),box(d,(-2,-.2),(-1,3),(-.2,.3))))
        sc(f'{nm}_slot_then_hole_a{a}',lambda d,mk=mk,f=f:S(d,mk(d,f()),box(d,(-2,-.2),(-1,3),(-.2,.3)),box(d,(.2,2),(.5,.9),(-.2,.3))))
        sc(f'{nm}_plug_a{a}',lambda d,mk=mk,f=f:(lambda c:U(d,S(d,c,box(d,(.7,2),(.5,.9),(-.2,.3))),X(d,mk(d,f()),box(d,(.7,2),(.5,.9),(-.2,.3)))))(mk(d,f())))
        sc(f'{nm}_halves_a{a}',lambda d,mk=mk,f=f:(lambda c,h:U(d,S(d,c,h),X(d,c,h)))(mk(d,f()),box(d,(-2,2),(-1,3),(0,2))))
        sc(f'{nm}_hhalves_a{a}',lambda d,mk=mk,f=f:(lambda c,h:U(d,S(d,c,h),X(d,c,h)))(mk(d,f()),box(d,(-2,2),(1,3),(-2,2))))
        sc(f'{nm}_ell_a{a}',lambda d,mk=mk,f=f:(lambda c,h:U(d,S(d,c,h),X(d,c,h)))(mk(d,f()),box(d,(-2,2),(1,3),(0,2))))
        sc(f'{nm}_4q_a{a}',lambda d,mk=mk,f=f:(lambda c,h,g:U(d,S(d,c,h,g),X(d,S(d,c,h),g),X(d,h,c)))(mk(d,f()),box(d,(-2,2),(-1,3),(0,2)),box(d,(-2,2),(1,3),(-2,2))))
# two slots touching at a corner on the wrap line (pieces meet round a vertex)
for a in (0,90):
    f=lambda a=a:axes_at((0,0,0),(1.,0,0) if a==0 else (0.,0,1.),(0,1,0))
    sc(f'touch_a{a}',lambda d,f=f:S(d,W(d,f()),box(d,(.2,2),(.5,.9),(-.3,0)),box(d,(.2,2),(.9,1.4),(0,.3))))
    sc(f'touchopen_a{a}',lambda d,f=f:S(d,W(d,f()),box(d,(.2,2),(-1,.9),(-.3,0)),box(d,(.2,2),(.9,3),(0,.3))))
    sc(f'touchopen3_a{a}',lambda d,f=f:S(d,W(d,f()),box(d,(.2,2),(-1,.9),(-.3,0)),box(d,(.2,2),(.9,3),(0,.3)),box(d,(-2,-.2),(-1,3),(0,.3))))
    # stacked collars, seams offset; block through the upper
    sc(f'stack_a{a}',lambda d,f=f:U(d,W(d,f()),W(d,axes_at((0,2,0),(1.,0,0),(0,1,0)))))
    sc(f'stackblk_a{a}',lambda d,f=f:U(d,W(d,f()),W(d,axes_at((0,2,0),(1.,0,0),(0,1,0))),box(d,(-2,-.5),(2.5,3.5),(-.2,.3))))
    sc(f'stackslot_a{a}',lambda d,f=f:S(d,U(d,W(d,f()),W(d,axes_at((0,2,0),(1.,0,0),(0,1,0)))),box(d,(-2,-.5),(-1,5),(-.2,.3))))
    sc(f'stackslotup_a{a}',lambda d,f=f:S(d,U(d,W(d,f()),W(d,axes_at((0,2,0),(1.,0,0),(0,1,0)))),box(d,(-2,-.5),(1.5,5),(-.2,.3))))
