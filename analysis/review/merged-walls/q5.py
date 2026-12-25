from q1 import *
import q1
scenes=q1.scenes; scenes.clear()
def one(n,f):
    def g():
        d=Doc(); return sig(d,f(d))
    scenes[n]=g
BL=lambda d,x=.8:box(d,(-3,x),(-3,3),(-1,1))
tips={'none':None,'post':lambda d:box(d,(1.2,3),(-.1,.1),(-1,1)),'flat':lambda d:box(d,(1.2,3),(-3,3),(-1,1)),'dent':lambda d:box(d,(1.2,3),(-.1,.1),(-.1,.1)),'off':lambda d:box(d,(1.2,3),(.05,.2),(-.1,.1)),'thru':lambda d:box(d,(1.1,1.2),(-.1,.1),(-1,1)),'top':lambda d:box(d,(1.,1.1),(-.1,.1),(.2,1)),'pin':lambda d:cyl(d,.05,2,slid(1.1,0,-1))}
for s in (0,30,90,180):
    for n,t in tips.items():
        def first(d,s=s,t=t): return S(d,T(d,s),BL(d),*([t(d)] if t else []))
        def seq(d,s=s,t=t): r=S(d,T(d,s),BL(d)); return S(d,r,t(d)) if t else r
        for w,f in(('first',first),('seq',seq)):
            one(f'{n}_{s}_{w}',f)
            one(f'{n}_{s}_{w}_again',lambda d,f=f:S(d,f(d),box(d,(-3,.95),(-3,3),(-1.2,1.2))))
            one(f'{n}_{s}_{w}_uni',lambda d,f=f:U(d,f(d),box(d,(0,.95),(-1.5,1.5),(-1.2,1.2))))
