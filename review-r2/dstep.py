import sys,math
# D prism in mm: radius R, chord x=d, cut angles, half height; optional square notch none
def make(R,d,cuts,h,path):
    a0=math.degrees(math.acos(d/R)); an=[a0]+cuts+[360-a0]; n=len(an)
    L=[]
    def e(s): L.append(s); return "#%d"%(len(L))
    pt=lambda p:e("CARTESIAN_POINT('',(%s))"%",".join("%.15g"%x if '.' in "%.15g"%x or 'e' in "%.15g"%x else "%.15g."%x for x in p))
    dr=lambda p:e("DIRECTION('',(%s))"%",".join("%.15g"%x if '.' in "%.15g"%x or 'e' in "%.15g"%x else "%.15g."%x for x in p))
    ax=lambda o,z,x:e("AXIS2_PLACEMENT_3D('',%s,%s,%s)"%(pt(o),dr(z),dr(x)))
    vec=lambda p:e("VECTOR('',%s,1.)"%dr(p))
    line=lambda o,p:e("LINE('',%s,%s)"%(pt(o),vec(p)))
    P=lambda a,z:(R*math.cos(math.radians(a)),R*math.sin(math.radians(a)),z)
    V={}
    for i,a in enumerate(an):
        for z in (-h,h): V[i,z]=e("VERTEX_POINT('',%s)"%pt(P(a,z)))
    ec=lambda a,b,c:e("EDGE_CURVE('',%s,%s,%s,.T.)"%(a,b,c))
    up=[ec(V[i,-h],V[i,h],line(P(an[i],-h),(0,0,1))) for i in range(n)]
    arc={}
    for z in (-h,h):
        c=e("CIRCLE('',%s,%.15g)"%(ax((0,0,z),(0,0,1),(1,0,0)),R) if '.' in "%.15g"%R else "CIRCLE('',%s,%d.)"%(ax((0,0,z),(0,0,1),(1,0,0)),R))
        for i in range(n-1): arc[i,z]=ec(V[i,z],V[i+1,z],c)
        arc['c',z]=ec(V[n-1,z],V[0,z],line(P(an[n-1],z),(0,1,0)))
    oe=lambda x,s:e("ORIENTED_EDGE('',*,*,%s,%s)"%(x,'.T.' if s else '.F.'))
    def face(loop,surf):
        lp=e("EDGE_LOOP('',(%s))"%",".join(oe(x,s) for x,s in loop)); b=e("FACE_OUTER_BOUND('',%s,.T.)"%lp)
        return e("ADVANCED_FACE('',(%s),%s,.T.)"%(b,surf))
    F=[]
    cy=e("CYLINDRICAL_SURFACE('',%s,%s)"%(ax((0,0,0),(0,0,1),(1,0,0)),"%d."%R))
    for i in range(n-1): F.append(face([(arc[i,-h],1),(up[i+1],1),(arc[i,h],0),(up[i],0)],cy))
    F.append(face([(arc['c',-h],1),(up[0],1),(arc['c',h],0),(up[n-1],0)],e("PLANE('',%s)"%ax((d,0,0),(1,0,0),(0,1,0)))))
    F.append(face([(arc[i,h],1) for i in range(n-1)]+[(arc['c',h],1)],e("PLANE('',%s)"%ax((0,0,h),(0,0,1),(1,0,0)))))
    F.append(face([(arc['c',-h],0)]+[(arc[i,-h],0) for i in reversed(range(n-1))],e("PLANE('',%s)"%ax((0,0,-h),(0,0,-1),(1,0,0)))))
    sh=e("CLOSED_SHELL('',(%s))"%",".join(F)); sb=e("MANIFOLD_SOLID_BREP('',%s)"%sh)
    lu=e("( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) )"); au=e("( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) )"); su=e("( NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT() )")
    un=e("UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-07),%s,'distance_accuracy_value','')"%lu)
    cx=e("( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((%s)) GLOBAL_UNIT_ASSIGNED_CONTEXT((%s,%s,%s)) REPRESENTATION_CONTEXT('','') )"%(un,lu,au,su))
    rep=e("ADVANCED_BREP_SHAPE_REPRESENTATION('',(%s),%s)"%(sb,cx))
    ac=e("APPLICATION_CONTEXT('automotive design')"); pc=e("PRODUCT_CONTEXT('',%s,'mechanical')"%ac); pr=e("PRODUCT('d','d','',(%s))"%pc)
    pf=e("PRODUCT_DEFINITION_FORMATION('','',%s)"%pr); pdc=e("PRODUCT_DEFINITION_CONTEXT('part definition',%s,'design')"%ac); pd=e("PRODUCT_DEFINITION('design','',%s,%s)"%(pf,pdc)); ps=e("PRODUCT_DEFINITION_SHAPE('','',%s)"%pd); e("SHAPE_DEFINITION_REPRESENTATION(%s,%s)"%(ps,rep))
    open(path,"w").write("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\nFILE_NAME('d','2026-12-29T00:00:00',(''),(''),'','','');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }'));\nENDSEC;\nDATA;\n"+"".join("#%d = %s;\n"%(i+1,s) for i,s in enumerate(L))+"ENDSEC;\nEND-ISO-10303-21;\n")
S="/root/.local/share/cad-work/review-12183-r2-scratch/"
make(10,3,[180.],30.,S+"d_mid.step"); make(10,3,[75.],30.,S+"d_sliver.step"); make(10,3,[75.,180.],30.,S+"d_sliver2.step"); make(10,3,[75.,285.],30.,S+"d_two.step")
def cone(mid,s,h,cuts,path):
    n=len(cuts); L=[]
    def e(x): L.append(x); return "#%d"%len(L)
    num=lambda x:(lambda q:q if ('.' in q) else (q.replace('e','.e') if 'e' in q else q+'.'))("%.16g"%x)
    pt=lambda p:e("CARTESIAN_POINT('',(%s))"%",".join(map(num,p))); dr=lambda p:e("DIRECTION('',(%s))"%",".join(map(num,p)))
    ax=lambda o,z,x:e("AXIS2_PLACEMENT_3D('',%s,%s,%s)"%(pt(o),dr(z),dr(x)))
    r=lambda z:mid-s*z
    C=lambda a:(math.cos(math.radians(a)),math.sin(math.radians(a)))
    P=lambda a,z:(r(z)*C(a)[0],r(z)*C(a)[1],z)
    V={(i,z):e("VERTEX_POINT('',%s)"%pt(P(a,z))) for i,a in enumerate(cuts) for z in(-h,h)}
    ec=lambda a,b,c:e("EDGE_CURVE('',%s,%s,%s,.T.)"%(a,b,c)); k=math.hypot(1,s)
    up=[ec(V[i,-h],V[i,h],e("LINE('',%s,%s)"%(pt(P(a,-h)),e("VECTOR('',%s,1.)"%dr((-s*C(a)[0]/k,-s*C(a)[1]/k,1/k)))))) for i,a in enumerate(cuts)]
    arc={}
    for z in(-h,h):
        c=e("CIRCLE('',%s,%s)"%(ax((0,0,z),(0,0,1),(1,0,0)),num(r(z))))
        for i in range(n): arc[i,z]=ec(V[i,z],V[(i+1)%n,z],c)
    oe=lambda x,q:e("ORIENTED_EDGE('',*,*,%s,%s)"%(x,'.T.' if q else '.F.'))
    def face(loop,surf):
        lp=e("EDGE_LOOP('',(%s))"%",".join(oe(x,q) for x,q in loop)); b=e("FACE_OUTER_BOUND('',%s,.T.)"%lp); return e("ADVANCED_FACE('',(%s),%s,.T.)"%(b,surf))
    # axis along the way the cone widens
    d=-1 if s>0 else 1
    cs=e("CONICAL_SURFACE('',%s,%s,%s)"%(ax((0,0,0),(0,0,d),(1,0,0)),num(mid),num(math.atan(abs(s))))) if s else e("CYLINDRICAL_SURFACE('',%s,%s)"%(ax((0,0,0),(0,0,1),(1,0,0)),num(mid)))
    F=[face([(arc[i,-h],1),(up[(i+1)%n],1),(arc[i,h],0),(up[i],0)],cs) for i in range(n)]
    F.append(face([(arc[i,h],1) for i in range(n)],e("PLANE('',%s)"%ax((0,0,h),(0,0,1),(1,0,0)))))
    F.append(face([(arc[i,-h],0) for i in reversed(range(n))],e("PLANE('',%s)"%ax((0,0,-h),(0,0,-1),(1,0,0)))))
    sh=e("CLOSED_SHELL('',(%s))"%",".join(F)); sb=e("MANIFOLD_SOLID_BREP('',%s)"%sh)
    lu=e("( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) )"); au=e("( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) )"); su=e("( NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT() )")
    un=e("UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-07),%s,'distance_accuracy_value','')"%lu)
    cx=e("( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((%s)) GLOBAL_UNIT_ASSIGNED_CONTEXT((%s,%s,%s)) REPRESENTATION_CONTEXT('','') )"%(un,lu,au,su))
    rep=e("ADVANCED_BREP_SHAPE_REPRESENTATION('',(%s),%s)"%(sb,cx))
    ac=e("APPLICATION_CONTEXT('automotive design')"); pc=e("PRODUCT_CONTEXT('',%s,'mechanical')"%ac); pr=e("PRODUCT('d','d','',(%s))"%pc)
    pf=e("PRODUCT_DEFINITION_FORMATION('','',%s)"%pr); pdc=e("PRODUCT_DEFINITION_CONTEXT('part definition',%s,'design')"%ac); pd=e("PRODUCT_DEFINITION('design','',%s,%s)"%(pf,pdc)); ps=e("PRODUCT_DEFINITION_SHAPE('','',%s)"%pd); e("SHAPE_DEFINITION_REPRESENTATION(%s,%s)"%(ps,rep))
    open(path,"w").write("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\nFILE_NAME('d','2026-12-29T00:00:00',(''),(''),'','','');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }'));\nENDSEC;\nDATA;\n"+"".join("#%d = %s;\n"%(i+1,x) for i,x in enumerate(L))+"ENDSEC;\nEND-ISO-10303-21;\n")
for nm,sl in(("c1",0.1),("c2",-0.25)):
    for w,t in(("0",0.),("t",1.)):
        cone(10-t*math.hypot(1,sl),sl,30-t,[-45.,45.,135.,225.],S+nm+w+".step")
