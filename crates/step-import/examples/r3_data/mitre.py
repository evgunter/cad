"""The plate family's volume again: each level's outline, as chords, moved in with mitred corners."""
import sys,re,math
from shapely.geometry import Point,Polygon,box
from shapely.ops import unary_union
Q=int(sys.argv[3]) if len(sys.argv)>3 else 512
def shape(o):
    w=o.split(); k=w[0][1:]; f=[float(x) for x in w[1:] if ',' not in x]
    if k=='box': return box(f[0],f[2],f[1],f[3]),f[4],f[5]
    if k=='cylz': return Point(f[0],f[1]).buffer(f[3],quad_segs=Q),f[4],f[5]
    return Polygon([tuple(map(float,x.split(','))) for x in w[3:]]),f[0],f[1]
names=sys.argv[2].split(',') if sys.argv[2]!='all' else None
for l in open(sys.argv[1]):
    n=l.split(' ;')[0]
    if names and n not in names: continue
    t=float(l.split(';')[1]); h=float(l.split(';')[2].split(',')[2]); ops=[o.strip() for o in l.split('=')[0].split(';')[3:]]
    P=[shape(o) for o in ops if o[0]=='+']; M=[shape(o)[0] for o in ops if o[0]=='-']
    H=unary_union(M) if M else Polygon(); lev=sorted({p[2] for p in P}); a=0; v=hv=0
    solid=[]
    for z in lev:
        g=unary_union([p[0] for p in P if p[2]>=z])
        if a<h: g=g.difference(H)
        solid.append((a,z,g)); a=z
    off=lambda g:g.buffer(-t,join_style='mitre',mitre_limit=1e6)
    v=sum(g.area*(z-a) for a,z,g in solid)
    # the hollow's levels: a top at z comes down by t but for the opened one
    lo=t
    for a,z,g in solid:
        top=z if z==h else z-t
        hv+=off(g).area*(top-lo); lo=top
    print(n,'%.4f'%(v-hv))
