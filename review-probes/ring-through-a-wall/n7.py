from lib import *
from n1 import col,con,az,R,W1,W2,K
scenes={}
def sc(name,f,**k):
    def g():
        d=Doc(); return sig(d,f(d),**k)
    scenes[name]=g
cap=lambda d,s,x=.8:S(d,R(d,s),box(d,(-3,x),(-3,3),(-1,1)))
# second operation on a flat-cut ring's end
for s in (0,15,90):
    for nm,t in {'blk':lambda d:box(d,(.4,.9),(-1.4,1.4),(-.5,.5)),'blk2':lambda d:box(d,(1.,2.),(-1.4,1.4),(-.5,.5)),'again':lambda d:box(d,(0.,1.),(-2,2),(-1,1)),
                 'post':lambda d:box(d,(.95,1.1),(-.08,.09),(-1,1)),'halfz':lambda d:box(d,(0,3),(-2,2),(.02,1)),'corner':lambda d:box(d,(1.1,2),(.05,1),(.02,1)),'pocket':lambda d:box(d,(1.15,2),(-.1,.12),(-.09,.1))}.items():
        for o,f in (('U',U),('S',S),('X',X)):
            sc(f'cap_{nm}_{o}_s{s}',lambda d,s=s,t=t,f=f:f(d,cap(d,s),t(d)))
# second operation on the cut-open upper collar, across its lost seam (seam b=0 at +x)
for a,b in ((90,0),(0,0)):
    cut=lambda d,a=a,b=b:S(d,U(d,col(d,a,0),col(d,b,2)),K(d,-2,1.5,5))
    for nm,t in {'bore':lambda d:cyl(d,.25,3,axes_at((0,3,0),(0,1,0),(0,0,1))),'peg':lambda d:cyl(d,.25,1.5,axes_at((.2,3,0),(0,1,0),(0,0,1))),
                 'win':lambda d:box(d,(.3,2),(2.6,3.2),(-.2,.25)),'boss':lambda d:box(d,(.3,1.4),(2.6,3.2),(-.2,.25)),'rod':lambda d:cyl(d,.4,4,axes_at((1.1,1,0),(1,0,0),(0,0,-1))),
                 'ring':lambda d:ring(d,.4,.1,f=axes_at((1,3,0),(1,0,0),(0,1,0))),'flat':lambda d:box(d,(.8,2),(2.2,3.5),(-2,2)),'top':lambda d:box(d,(.2,2),(3.1,5),(-.3,.4))}.items():
        for o,f in (('U',U),('S',S),('X',X)):
            sc(f'col_{nm}_{o}_{a}_{b}',lambda d,t=t,f=f,cut=cut:f(d,cut(d),t(d)))
