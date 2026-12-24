from lib import *
from s1 import B1
import math
scenes={}
def sc(name,f,**k):
    def g():
        d=Doc(); return sig(d,f(d),**k)
    scenes[name]=g
R=lambda d,s:ring(d,seam=s)
# rounded-shaft: single ring notch shapes where pieces meet round a vertex
for s in (0,20,180):
    sc(f'capz_s{s}',lambda d,s=s:S(d,R(d,s),box(d,(-3,3),(-3,3),(-1,.15))))
    sc(f'capcorner_s{s}',lambda d,s=s:X(d,R(d,s),box(d,(.9,3),(-.2,.25),(-.12,.13))))
    sc(f'dimple_s{s}',lambda d,s=s:S(d,R(d,s),cyl(d,.1,.3,axes_at((1.2,0,0),(0,1,0),(0,0,1)))))
    sc(f'stub_s{s}',lambda d,s=s:U(d,R(d,s),cyl(d,.1,.6,axes_at((1.1,0,0),(0,1,0),(0,0,1)))))
    sc(f'ballend_s{s}',lambda d,s=s:X(d,R(d,s),cyl(d,.25,3.,axes_at((0,0,0),(0,1,0),(0,0,1)))))
    sc(f'slab_s{s}',lambda d,s=s:X(d,R(d,s),box(d,(-3,3),(-.2,.3),(-1,1))))
    sc(f'slabx_s{s}',lambda d,s=s:X(d,R(d,s),box(d,(.6,1.1),(-3,3),(-1,1))))
