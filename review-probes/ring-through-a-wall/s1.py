from lib import *
scenes={}
def sc(name,f,**k):
    def g():
        d=Doc(); n=f(d); 
        if k.get('port') is None: return sig(d,n,**k)
        return sig(d,n,**k)
    scenes[name]=g
B1=dict(x=(-1.6,-.5),y=(-.45,.35),z=(-.5,.5))
B2=dict(x=(.5,1.6),y=(-.41,.37),z=(-.52,.47))
B3=dict(x=(-.43,.36),y=(.5,1.6),z=(-.54,.46))
for s in (0,37,90,150,180):
    for o in (0,1):
        sc(f'ring_blk_s{s}_o{o}',lambda d,s=s,o=o:(lambda a,b:U(d,*((a,b) if o==0 else (b,a))))(ring(d,seam=s),box(d,**B1)))
for s in (0,90,180,45):
    sc(f'ring_minus_blk_s{s}',lambda d,s=s:S(d,ring(d,seam=s),box(d,**B1)))
    sc(f'ring_and_blk_s{s}',lambda d,s=s:X(d,ring(d,seam=s),box(d,**B1)))
    sc(f'blk_minus_ring_s{s}',lambda d,s=s:(lambda r,b:S(d,b,r))(ring(d,seam=s),box(d,**B1)))
    sc(f'ring_2blk_s{s}',lambda d,s=s:U(d,ring(d,seam=s),box(d,**B1),box(d,**B2)))
    sc(f'ring_minus_2blk_s{s}',lambda d,s=s:S(d,ring(d,seam=s),box(d,**B1),box(d,**B2)))
    sc(f'ring_minus_3blk_s{s}',lambda d,s=s:S(d,ring(d,seam=s),box(d,**B1),box(d,**B2),box(d,**B3)))
    # radial cut: half ring, faces y=0
    sc(f'ring_minus_half_s{s}',lambda d,s=s:S(d,ring(d,seam=s),box(d,(-2,2),(-2,0),(-1,1))))
    sc(f'ring_minus_quarter_s{s}',lambda d,s=s:S(d,ring(d,seam=s),box(d,(0,2),(0,2),(-1,1))))
    # half in z : cut along the band edge
    sc(f'ring_minus_top_s{s}',lambda d,s=s:S(d,ring(d,seam=s),box(d,(-2,2),(-2,2),(0,1))))
    sc(f'ring_minus_top1_s{s}',lambda d,s=s:S(d,ring(d,seam=s),box(d,(-2,2),(-2,2),(.1,1))))
    sc(f'ring_minus_topbox_s{s}',lambda d,s=s:S(d,ring(d,seam=s),box(d,(.2,2),(-.3,.4),(.1,1))))
# bead across the seam: member orders of three
def bead(d): return box(d,(.95,1.08),(-.1,.13),(.2,.42))
from itertools import permutations
for p in permutations('RBW'):
    sc('order_'+''.join(p),lambda d,p=p:(lambda q:U(d,*[q[c] for c in p]))({'R':ring(d),'B':bead(d),'W':box(d,**B1)}),names=True)
