# exact truth for a mesh = boundary of a union of grid cells (first N-4 triangles) + one tetrahedron (last 4),
# after scaling by sc and narrowing to f32. Winding(p) = [p in filled union] + s*[p in tet], s=+1 outward, -1 inward.
from fractions import Fraction as F
import itertools, ast, sys, re, struct
from exact2 import sub, cross, dot, in_tet, seg_tri, rank
def f32(x): return struct.unpack('f', struct.pack('f', x))[0]
def winding(T, p, d):
    w=0
    for t in T:
        n=cross(sub(t[1],t[0]),sub(t[2],t[0]))
        g=dot(n,d); f=dot(n,sub(p,t[0]))
        if g==0:
            assert f!=0; continue
        s=-f/g
        if s<=0:
            assert s!=0; continue
        x=tuple(pi+s*di for pi,di in zip(p,d))
        sg=[dot(n,cross(sub(t[(i+1)%3],t[i]),sub(x,t[i]))) for i in range(3)]
        assert all(v!=0 for v in sg)
        if all(v>0 for v in sg): w += 1 if g>0 else -1
    return w
def box_parts(lo,hi):
    V=[tuple((hi if (i>>k)&1 else lo)[k] for k in range(3)) for i in range(8)]
    E=[(V[i],V[j]) for i in range(8) for j in range(i+1,8) if bin(i^j).count('1')==1]
    Q=[[0,1,3,2],[4,5,7,6],[0,1,5,4],[2,3,7,6],[0,2,6,4],[1,3,7,5]]
    Tr=[]
    for q in Q: Tr+=[(V[q[0]],V[q[1]],V[q[2]]),(V[q[0]],V[q[2]],V[q[3]])]
    return V,E,Tr
def in_box(lo,hi,p): return all(lo[k]<=p[k]<=hi[k] for k in range(3))
def dim_tet_box(A,lo,hi):
    V,E,Tr=box_parts(lo,hi)
    pts=[p for p in A if in_box(lo,hi,p)]+[p for p in V if in_tet(A,p)]
    for p,q in itertools.combinations(A,2):
        for t in Tr: pts+=seg_tri(p,q,t)
    for p,q in E:
        for f in itertools.combinations(A,3): pts+=seg_tri(p,q,f)
    return rank(pts)
for line in open(sys.argv[1]):
    it=re.search(r'it=(\d+)',line).group(1); sc=float(re.search(r'sc=([0-9.e-]+)',line).group(1))
    said=re.search(r'wind (-?\d+)',line); said=said.group(1) if said else 'side'
    tris=ast.literal_eval(line.split('tris=')[1])
    T=[[tuple(F(c) for c in p) for p in t] for t in tris]; poly=T[:-4]; tet=T[-4:]
    A=sorted(set(p for t in tet for p in t)); assert len(A)==4
    c=tuple(sum(p[i] for p in A)/4 for i in range(3))
    a,b,cc=tet[0]; outward = dot(cross(sub(b,a),sub(cc,a)),sub(a,c))>0
    assert all((dot(cross(sub(t[1],t[0]),sub(t[2],t[0])),sub(t[0],c))>0)==outward for t in tet)
    g=[F(f32(k*sc)) for k in range(4)]
    BIG=F(10)**45
    ext=[-BIG]+g+[BIG]   # cells -1..3 per axis, outer ones stand for all space outside the grid
    d=(F(1),F(3,7),F(5,11))
    verdict='PASS'; why=[]
    for ix in range(5):
        for iy in range(5):
            for iz in range(5):
                lo=(ext[ix],ext[iy],ext[iz]); hi=(ext[ix+1],ext[iy+1],ext[iz+1])
                inner = 1<=ix<=3 and 1<=iy<=3 and 1<=iz<=3
                filled=False
                if inner:
                    ctr=tuple((lo[k]+hi[k])/2 for k in range(3)); w=winding(poly,ctr,d); assert w in (0,1); filled=(w==1)
                dm=dim_tet_box(A,lo,hi)
                if outward and filled and dm>=2: verdict='FAIL'; why.append(f'tet meets filled cell {(ix-1,iy-1,iz-1)} in dim {dm}: winds 2' if dm==3 else f'tet face on filled cell {(ix-1,iy-1,iz-1)}')
                if (not outward) and (not filled) and dm==3: verdict='FAIL'; why.append(f'inward tet reaches empty cell {(ix-1,iy-1,iz-1)}: winds -1')
    print(f'it={it} sc={sc} tet {"outward" if outward else "inward"}; read refused saying winding {said}; exact truth: {verdict}; {why[:2]}')
