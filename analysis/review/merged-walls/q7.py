from q2 import ball
from q3 import *
import q1
scenes=q1.scenes; scenes.clear()
def one(n,f):
    def g():
        d=Doc(); return sig(d,f(d))
    scenes[n]=g
far=5.
tools={'none':None,'post':lambda d:box(d,(.9,3),(-.1,.1),(-3,3)),'dent':lambda d:box(d,(.9,3),(-.1,.1),(-.1,.1)),'off':lambda d:box(d,(.85,3),(.05,.2),(-.1,.1)),'low':lambda d:box(d,(.6,.8),(-.1,.1),(0,3))}
# a ball's cap: x>.5, notched, cut again x<.7, or a level cut or pocket that crosses nothing
for a in (0,90,180,270):
    for n,t in tools.items():
        for w in ('first','seq'):
            def f(d,a=a,t=t,w=w):
                b=ball(d,1.,a=a); c=box(d,(-3,.5),(-3,3),(-3,3))
                if not t: return S(d,b,c)
                return S(d,b,c,t(d)) if w=='first' else S(d,S(d,b,c),t(d))
            one(f'ball_{n}_{a}_{w}',f)
            one(f'ball_{n}_{a}_{w}_again',lambda d,f=f:S(d,f(d),box(d,(-3,.7),(-3,3),(-3,3))))
            one(f'ball_{n}_{a}_{w}_uni',lambda d,f=f:U(d,f(d),box(d,(-1,.7),(-2,2),(-2,2))))
# a wall opened by a slot whose seam goes, then a feature inside the glued face; outside wall and bore
for a in (0,45,90,180):
    for k,mk in {'col':lambda d,a:col(d,a,0,4),'pipe':lambda d,a:col(d,a,0,4,.5),'cone':lambda d,a:con(d,a,0,1.2,.8,4),'conepipe':lambda d,a:con(d,a,0,1.2,.8,4,ri=.5)}.items():
        op=lambda d,mk=mk,a=a:S(d,mk(d,a),box(d,(-3,0),(-1,5),(0,.3)) if 'cone' in k else box(d,(-3,-.3),(-1,5),(-.2,.3)))
        two=lambda d,k=k,mk=mk:S(d,U(d,mk(d,0),mk(d,0) if 0 else (con(d,90,4,.8,.6) if 'cone' in k else col(d,90,4))),box(d,(-3,0),(-1,7),(0,.3)))
        for bn,b in (('open',op),('stack',two)):
            for nn,nt in {'plain':None,'notch':lambda d:box(d,(.3,3),(3.,3.4),(-.1,.1)) if 0 else box(d,(.0,3),(3.,3.4),(0,.3))}.items():
                base=(lambda d,b=b,nt=nt:S(d,b(d),nt(d)) if nt else b(d))
                for fn,F in {'pin':lambda d,x:S(d,x,cyl(d,.12,4,axes_at((0,1.5,0),(0,1,0),(0,0,1)))),'peg':lambda d,x:U(d,x,cyl(d,.12,2,axes_at((0,1.5,0),(0,1,0),(0,0,1)))),'sq':lambda d,x:S(d,x,box(d,(0,3),(1.4,1.6),(0,.2))),'ball':lambda d,x:S(d,x,ball(d,.3,(1.05,1.5,.02))),'flat':lambda d,x:S(d,x,box(d,(.9,3),(-1,9),(-3,3))),'bite':lambda d,x:S(d,x,box(d,(.9,3),(1,2),(-3,3)))}.items():
                    one(f'{k}_{bn}_{nn}_{fn}_{a}',lambda d,base=base,F=F:F(d,base(d)))
