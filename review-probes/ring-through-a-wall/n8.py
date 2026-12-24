from lib import *
from n1 import R
scenes={}
def sc(name,f,**k):
    def g():
        d=Doc(); return sig(d,f(d),**k)
    scenes[name]=g
A=lambda d,x=.8:box(d,(-3,x),(-3,3),(-1,1))
B=lambda d,x=1.1:box(d,(x,3),(-3,3),(-1.1,1.1))
for s in (0,15,30):
    sc(f'slice_ab_s{s}',lambda d,s=s:S(d,R(d,s),A(d),B(d)))
    sc(f'slice_ba_s{s}',lambda d,s=s:S(d,R(d,s),B(d),A(d)))
    sc(f'trim_s{s}',lambda d,s=s:S(d,S(d,R(d,s),A(d)),box(d,(-3,.95),(-3,3),(-1.2,1.2))))
    sc(f'endcap_s{s}',lambda d,s=s:U(d,S(d,R(d,s),A(d)),box(d,(.6,.82),(-1.4,1.4),(-.5,.5))))
