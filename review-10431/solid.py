# The STEP text of a solid 2 m tall whose wall is one arc of degree p (walls.py's template).
import sys
from fractions import Fraction as F
from math import comb,sqrt
def mul(a,b):
    p,q=len(a)-1,len(b)-1
    o=[F(0)]*(p+q+1)
    for i,x in enumerate(a):
        for j,y in enumerate(b): o[i+j]+=comb(p,i)*comb(q,j)*x*y
    return [v/comb(p+q,k) for k,v in enumerate(o)]
def gen(p,w1,rational=True,H=2.0):
    w1=F(w1)
    X,Y,W=[F(1),w1,F(0)],[F(0),w1,F(1)],[F(1),w1,F(1)]
    n=p-2
    g=[[F(1),F(5,4),F(7,8)][i%3] for i in range(n+1)]
    if n: X,Y,W=mul(X,g),mul(Y,g),mul(W,g)
    pts=[(float(x/w),float(y/w)) for x,y,w in zip(X,Y,W)]; ws=[float(w) for w in W]
    if not rational: # polynomial: bezier through a plain control polygon
        pts=[(1-(i/p)**1.0*1.0+0.0,0.0) for i in range(p+1)]
        pts=[(1-(i/p)**2 if p<2 else 1-(i*(i-1))/(p*(p-1)), 2*i/p-(i*(i-1))/(p*(p-1))) for i in range(p+1)]
    L=[];
    def e(s): L.append(s); return len(L)
    P=lambda x,y,z:e(f"CARTESIAN_POINT('', ({x!r}, {y!r}, {z!r}))")
    D=lambda x,y,z:e(f"DIRECTION('', ({x!r}, {y!r}, {z!r}))")
    V={}
    for n_,(x,y,z) in dict(A0=(1.,0.,0.),B0=(0.,1.,0.),A1=(1.,0.,H),B1=(0.,1.,H)).items():
        V[n_]=(e(f"VERTEX_POINT('', #{P(x,y,z)})"),(x,y,z))
    def line(a,b):
        (va,a),(vb,b)=V[a],V[b]; d=[y-x for x,y in zip(a,b)]; l=sqrt(sum(t*t for t in d))
        ln=e(f"LINE('', #{P(*a)}, #{e(f'VECTOR({chr(39)*2}, #{D(*[t/l for t in d])}, 1.0)')})")
        return e(f"EDGE_CURVE('', #{va}, #{vb}, #{ln}, .T.)")
    refs=lambda l:"("+", ".join(f"#{i}" for i in l)+")"
    kn=f"({p+1}, {p+1}), (0.0, 1.0), .UNSPECIFIED."
    def arc(a,b,z):
        r=refs([P(x,y,z) for x,y in pts])
        if rational: c=e(f"( BOUNDED_CURVE() B_SPLINE_CURVE({p}, {r}, .UNSPECIFIED., .U., .U.) B_SPLINE_CURVE_WITH_KNOTS({kn}) CURVE() GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE(({', '.join(map(repr,ws))})) REPRESENTATION_ITEM('') )")
        else: c=e(f"B_SPLINE_CURVE_WITH_KNOTS('', {p}, {r}, .UNSPECIFIED., .U., .U., {kn})")
        return e(f"EDGE_CURVE('', #{V[a][0]}, #{V[b][0]}, #{c}, .T.)")
    a0,a1=arc('A0','B0',0.0),arc('A1','B1',H)
    c0,c1=line('B0','A0'),line('B1','A1'); ua,ub=line('A0','A1'),line('B0','B1')
    net="("+", ".join(refs([P(x,y,0.0),P(x,y,H)]) for x,y in pts)+")"
    skn=f"({p+1}, {p+1}), (2, 2), (0.0, 1.0), (0.0, 1.0), .UNSPECIFIED."
    if rational:
        wn="("+", ".join(f"({w!r}, {w!r})" for w in ws)+")"
        s=e(f"( BOUNDED_SURFACE() B_SPLINE_SURFACE({p}, 1, {net}, .UNSPECIFIED., .U., .U., .U.) B_SPLINE_SURFACE_WITH_KNOTS({skn}) GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_SURFACE({wn}) REPRESENTATION_ITEM('') SURFACE() )")
    else: s=e(f"B_SPLINE_SURFACE_WITH_KNOTS('', {p}, 1, {net}, .UNSPECIFIED., .U., .U., .U., {skn})")
    def plane(o,n,u): return e(f"PLANE('', #{e(f'AXIS2_PLACEMENT_3D({chr(39)*2}, #{P(*o)}, #{D(*n)}, #{D(*u)})')})")
    def face(sf,es):
        os=[e(f"ORIENTED_EDGE('', *, *, #{i}, .{'T' if t else 'F'}.)") for i,t in es]
        return e(f"ADVANCED_FACE('', (#{e(f'FACE_OUTER_BOUND({chr(39)*2}, #{e(f'EDGE_LOOP({chr(39)*2}, {refs(os)})')}, .T.)')}), #{sf}, .T.)")
    h=-sqrt(.5)
    fs=[face(s,[(a0,1),(ub,1),(a1,0),(ua,0)]),
        face(plane((0.,0.,0.),(0.,0.,-1.),(1.,0.,0.)),[(c0,0),(a0,0)]),
        face(plane((0.,0.,H),(0.,0.,1.),(1.,0.,0.)),[(a1,1),(c1,1)]),
        face(plane((1.,0.,0.),(h,h,0.),(0.,0.,1.)),[(c0,1),(ua,1),(c1,0),(ub,0)])]
    br=e(f"MANIFOLD_SOLID_BREP('', #{e(f'CLOSED_SHELL({chr(39)*2}, {refs(fs)})')})")
    ax=e(f"AXIS2_PLACEMENT_3D('', #{P(0.,0.,0.)}, #{D(0.,0.,1.)}, #{D(1.,0.,0.)})")
    m=e("( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($, .METRE.) )"); r=e("( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($, .RADIAN.) )"); sr=e("( NAMED_UNIT(*) SI_UNIT($, .STERADIAN.) SOLID_ANGLE_UNIT() )")
    un=e(f"UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.0E-6), #{m}, 'distance_accuracy_value', '')")
    cx=e(f"( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{un})) GLOBAL_UNIT_ASSIGNED_CONTEXT((#{m}, #{r}, #{sr})) REPRESENTATION_CONTEXT('Context #1', '3D') )")
    sh=e(f"ADVANCED_BREP_SHAPE_REPRESENTATION('', (#{ax}, #{br}), #{cx})")
    ac=e("APPLICATION_CONTEXT('core data for automotive mechanical design processes')")
    e(f"APPLICATION_PROTOCOL_DEFINITION('international standard', 'automotive_design', 2000, #{ac})")
    pc=e(f"PRODUCT_CONTEXT('', #{ac}, 'mechanical')"); pr=e(f"PRODUCT('x', 'x', '', (#{pc}))"); pf=e(f"PRODUCT_DEFINITION_FORMATION('', '', #{pr})")
    pdc=e(f"PRODUCT_DEFINITION_CONTEXT('part definition', #{ac}, 'design')"); pd=e(f"PRODUCT_DEFINITION('design', '', #{pf}, #{pdc})"); ps=e(f"PRODUCT_DEFINITION_SHAPE('', '', #{pd})")
    e(f"SHAPE_DEFINITION_REPRESENTATION(#{ps}, #{sh})"); e(f"PRODUCT_RELATED_PRODUCT_CATEGORY('part', $, (#{pr}))")
    return "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''), '2;1');\nFILE_NAME('x.step', '1970-01-01T00:00:00', (''), (''), 'x', '', '');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }'));\nENDSEC;\nDATA;\n"+"".join(f"#{i+1} = {s};\n" for i,s in enumerate(L))+"ENDSEC;\nEND-ISO-10303-21;\n"
