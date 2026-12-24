from lib import *
from placing import moves
import math
scenes={}
def splitter(d,body,a,b,c):
    fr=d.insert(Node.datum(d.world,Placed.unmated(moves(d,axes_at(a,b,c)))))
    return d.insert(Node.split(body,RoleRead(fr,'xy')))
def sp(name,mk,a,b,c):
    for port in (0,1):
        def g(port=port):
            d=Doc(); n=splitter(d,mk(d),a,b,c); return sig(d,n,port=port)
        scenes[f'{name}_p{port}']=g
def sc(name,f,**k):
    def g():
        d=Doc(); return sig(d,f(d),**k)
    scenes[name]=g
def az(a): 
    a=math.radians(a); return (round(math.cos(a),15)+0.,0.,round(math.sin(a),15)+0.)
def col(d,a,y0,h=2,ri=0): return rev(d,[(ri,0),(1,0),(1,h),(ri,h)],axes_at((0,y0,0),az(a),(0,1,0)))
r2=math.sqrt(.5)
for ri in (0,.6):
  for sa,sb in ((0,180),(180,180),(90,170),(0,0)):
    st=lambda d,sa=sa,sb=sb,ri=ri:U(d,col(d,sa,0,2,ri),col(d,sb,2,2,ri))
    # plane x+y=2 (through the shared rim at z=+-1): in-plane axes (1,-1,0)/r2 and z
    sp(f'obl_{sa}_{sb}_ri{ri}',st,(0,2,0),(r2,-r2,0),(0,0,1))
    # the same cut by a big box: keep y<2-x
    big=lambda d:box(d,(-6,6),(-6,6),(0,6),axes_at((0,2,0),(r2,-r2,0),(0,0,-1)))
    sc(f'oblbox_{sa}_{sb}_ri{ri}_sub',lambda d,st=st,big=big:S(d,st(d),big(d)))
    sc(f'oblbox_{sa}_{sb}_ri{ri}_and',lambda d,st=st,big=big:X(d,st(d),big(d)))
    # parallel cut
    sp(f'par_{sa}_{sb}_ri{ri}',st,(0,0,.2),(1,0,0),(0,1,0))
for sa in (0,90,180): sp(f'one_{sa}',lambda d,sa=sa:col(d,sa,0),(0,1,0),(r2,-r2,0),(0,0,1))
