"""Hyperbola-sided: half a cone with a pocket of plane sides along the axis, no bound labelled outer; edges as conics or as splines run at an uneven speed."""
import sys,math
def make(path,al,spl,label,mid=0.15,H=0.1,z=(.4,.7),ph=(60,120),per=1e-9,spd=6.):
    al=math.radians(al); T=math.tan(al); R=H*T; z1,z2=z[0]*H,z[1]*H; f1,f2=map(math.radians,ph); cc=.3*z1*T; yb=.3*z1*T
    L=[]; 
    def e(s): L.append(s); return len(L)+20
    f=lambda x:('%.17g'%x if ('.' in '%.17g'%x or 'e' in '%.17g'%x) else '%.17g.'%x).replace('e','E') 
    def num(x):
        s=f(x); return s if '.' in s else s.replace('E','.E')
    P=lambda p:e("CARTESIAN_POINT('',(%s))"%','.join(map(num,p)))
    D=lambda p:e("DIRECTION('',(%s))"%','.join(map(num,p)))
    ax=lambda o,n,x:e("AXIS2_PLACEMENT_3D('',#%d,#%d,#%d)"%(P(o),D(n),D(x)))
    cy=lambda r,p,zz:(r*math.cos(p),r*math.sin(p),zz)
    V={'A':(0,0,0),'B':(R,0,H),'C':(-R,0,H)}; polar={}
    for i,p in((1,f1),(2,f2)):
        for j,zz in((1,z1),(2,z2)):
            q=math.atan2(math.sqrt((zz*T)**2-cc*cc),cc if i==1 else -cc); polar['o%d%d'%(i,j)]=(zz*T,q,zz); V['i%d%d'%(i,j)]=(cc if i==1 else -cc,yb,zz)
    polar['B']=(R,0,H); polar['C']=(R,math.pi,H)
    for k,v in polar.items():
        if k[0] in'oi': V[k]=cy(*v)
    vid={k:e("VERTEX_POINT('',#%d)"%P(v)) for k,v in V.items()}
    E={}
    arcs=[('B','C'),('o11','o21'),('o12','o22')]
    lines=[('A','B'),('A','C'),('i11','i21'),('i12','i22'),('i11','i12'),('i21','i22'),('i11','o11'),('i12','o12'),('i21','o21'),('i22','o22'),('C','B')]
    wall={('B','C'),('o11','o21'),('o12','o22'),('A','B'),('A','C'),('o11','o12'),('o21','o22')}
    def spline(cp,w,kn,mu): 
        ids=[P(c) for c in cp]
        return e("(BOUNDED_CURVE() B_SPLINE_CURVE(2,(%s),.UNSPECIFIED.,.F.,.F.) B_SPLINE_CURVE_WITH_KNOTS((%s),(%s),.UNSPECIFIED.) CURVE() GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE((%s)) REPRESENTATION_ITEM(''))"%(','.join('#%d'%i for i in ids),','.join(map(str,mu)),','.join(map(num,kn)),','.join(map(num,w))))
    for a,b in arcs:
        r,p,zz=polar[a]; q=polar[b][1]
        if False:
            n=2 if q-p>2 else 1; cp=[];w=[]
            for k in range(n):
                s,t=p+(q-p)*k/n,p+(q-p)*(k+1)/n; h=(t-s)/2
                if k==0: cp.append(cy(r,s,zz)); w.append(1.)
                cp.append(cy(r/math.cos(h),s+h,zz)); w.append(math.cos(h)); cp.append(cy(r,t,zz)); w.append(1.)
            c=spline(cp,w,[k/n for k in range(n+1)],[3]+[2]*(n-1)+[3])
        else: c=e("CIRCLE('',#%d,%s)"%(ax((0,0,zz),(0,0,1),(1,0,0)),num(r)))
        E[a,b]=e("EDGE_CURVE('',#%d,#%d,#%d,.T.)"%(vid[a],vid[b],c))
    for a,b in lines:
        p,q=V[a],V[b]; d=[y-x for x,y in zip(p,q)]; n=math.sqrt(sum(x*x for x in d))
        if False:
            c=spline([p,[x+mid*y for x,y in zip(p,d)],q],[1.]*3,[0.,1.],[3,3])
        else: c=e("LINE('',#%d,#%d)"%(P(p),e("VECTOR('',#%d,1.)"%D([x/n for x in d]))))
        E[a,b]=e("EDGE_CURVE('',#%d,#%d,#%d,.T.)"%(vid[a],vid[b],c))
    for a,b,x in(('o11','o12',cc),('o21','o22',-cc)):
        (_,y0,w0),(_,y2,w2)=V[a],V[b]; B=lambda p,q:T*T*p[1]*q[1]-p[0]*q[0]-cc*cc*p[2]*q[2]
        p0,p2=(y0,w0,1.),(y2,w2,1.); l=(-y0,T*T*w0,-cc*cc); m=(-y2,T*T*w2,-cc*cc)
        X1=(l[1]*m[2]-l[2]*m[1],l[2]*m[0]-l[0]*m[2],l[0]*m[1]-l[1]*m[0]); p1=(X1[0]/X1[2],X1[1]/X1[2],1.)
        w=math.sqrt(-B(p0,p2)/(2*B(p1,p1)))
        # the same curve, its parameter drawn to one end
        g=spd if spl else 1.
        c=spline([(x,p0[0],p0[1]),(x,p1[0],p1[1]),(x,p2[0],p2[1])],[1.,w*g,g*g],[0.,1.],[3,3])
        E[a,b]=e("EDGE_CURVE('',#%d,#%d,#%d,.T.)"%(vid[a],vid[b],c))
    def face(loops,s,lab=None):
        bs=[]
        for k,l in enumerate(loops):
            oe=[]
            for a,b in zip(l,l[1:]+l[:1]):
                if (a,b) in E and not(len(l)==2 and (a,b)==('B','C') and False): oe.append(e("ORIENTED_EDGE('',*,*,#%d,.T.)"%E[a,b]))
                else: oe.append(e("ORIENTED_EDGE('',*,*,#%d,.F.)"%E[b,a]))
            lo=e("EDGE_LOOP('',(%s))"%','.join('#%d'%i for i in oe))
            bs.append(e("FACE_%sBOUND('',#%d,.T.)"%('OUTER_' if (k==lab) else '',lo)))
        return e("ADVANCED_FACE('',(%s),#%d,.T.)"%(','.join('#%d'%b for b in bs),s))
    pl=lambda o,n,x:e("PLANE('',#%d)"%ax(o,n,x)); O=(0,0,0); X=(1,0,0)
    F=[]
    # wall's top runs C->B along the arc; cap B->C arc then C->B chord
    def arcrev(): return E['B','C']
    oe=[e("ORIENTED_EDGE('',*,*,#%d,%s)"%(x,s)) for x,s in((E['A','C'],'.T.'),(E['B','C'],'.F.'),(E['A','B'],'.F.'))]
    lo=e("EDGE_LOOP('',(%s))"%','.join('#%d'%i for i in oe)); b0=e("FACE_%sBOUND('',#%d,.T.)"%('OUTER_' if label else '',lo))
    oe=[e("ORIENTED_EDGE('',*,*,#%d,%s)"%(x,s)) for x,s in((E['o11','o12'],'.T.'),(E['o12','o22'],'.T.'),(E['o21','o22'],'.F.'),(E['o11','o21'],'.F.'))]
    lo=e("EDGE_LOOP('',(%s))"%','.join('#%d'%i for i in oe)); b1=e("FACE_BOUND('',#%d,.T.)"%lo)
    cone=e("CONICAL_SURFACE('',#%d,%s,%s)"%(ax((0,0,H),(0,0,1),X),num(R),num(al)))
    F.append(e("ADVANCED_FACE('',(#%d,#%d),#%d,.T.)"%(b0,b1,cone)))
    oe=[e("ORIENTED_EDGE('',*,*,#%d,.T.)"%E['B','C']),e("ORIENTED_EDGE('',*,*,#%d,.T.)"%E['C','B'])]
    F.append(e("ADVANCED_FACE('',(#%d),#%d,.T.)"%(e("FACE_OUTER_BOUND('',#%d,.T.)"%e("EDGE_LOOP('',(#%d,#%d))"%tuple(oe))),pl((0,0,H),(0,0,1),X))))
    oe=[e("ORIENTED_EDGE('',*,*,#%d,%s)"%(x,s)) for x,s in((E['A','B'],'.T.'),(E['C','B'],'.F.'),(E['A','C'],'.F.'))]
    F.append(e("ADVANCED_FACE('',(#%d),#%d,.T.)"%(e("FACE_OUTER_BOUND('',#%d,.T.)"%e("EDGE_LOOP('',(#%d,#%d,#%d))"%tuple(oe))),pl(O,(0,-1,0),X))))
    F.append(face([['i11','i21','i22','i12']],pl((0,yb,0),(0,1,0),X),0))
    F.append(face([['i11','o11','o21','i21']],pl((0,0,z1),(0,0,1),X),0)); F.append(face([['i12','i22','o22','o12']],pl((0,0,z2),(0,0,-1),X),0))
    F.append(face([['i11','i12','o12','o11']],pl((cc,0,0),(-1,0,0),(0,0,1)),0)); F.append(face([['i21','o21','o22','i22']],pl((-cc,0,0),(1,0,0),(0,0,1)),0))
    sh=e("CLOSED_SHELL('',(%s))"%','.join('#%d'%i for i in F)); br=e("MANIFOLD_SOLID_BREP('',#%d)"%sh)
    head="""#1=(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($,.METRE.));
#2=(NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.));
#3=(NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT());
#4=UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(%s),#1,'distance_accuracy_value','');
#5=(GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#4)) GLOBAL_UNIT_ASSIGNED_CONTEXT((#1,#2,#3)) REPRESENTATION_CONTEXT('',''));
#6=CARTESIAN_POINT('',(0.,0.,0.));
#7=AXIS2_PLACEMENT_3D('',#6,$,$);
#8=ADVANCED_BREP_SHAPE_REPRESENTATION('',(#%d,#7),#5);
"""%(num(per),br)
    N=4000; sec=lambda z:(lambda r:cc*math.sqrt(r*r-cc*cc)+r*r*math.asin(cc/r)-2*cc*yb)(z*T); d=(z2-z1)/N
    vol=(math.pi/2)*R*R*H/3-d/3*sum(sec(z1+n*d)*(1 if n in(0,N) else 4 if n%2 else 2) for n in range(N+1))
    open(path,'w').write("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\nFILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\nENDSEC;\nDATA;\n"+head+''.join('#%d=%s;\n'%(k+21,s) for k,s in enumerate(L))+"ENDSEC;\nEND-ISO-10303-21;\n")
    return vol
if __name__=='__main__':
    out=open('hyp/vol.tsv','w')
    for al in (1,2,3,5,7,10,20,45,75):
        for spl in (0,1):
            for lab in (0,1):
                for zi,z in enumerate(((.4,.7),(.1,.12),(.9,.93),(.1,.95))):
                    p='hyp/a%d-%s-%s-z%d.step'%(al,'spl' if spl else 'con','lab' if lab else 'bare',zi)
                    out.write('%s\t%.15e\n'%(p,make(p,al,spl,lab,z=z)))
