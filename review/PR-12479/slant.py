"""A round rod cut by a plane that leans on its side at a small angle: the cut is an ellipse, printed as two splines (or one) that are bent
within `a` u of the plane and of the rod, and so a/sin(half the angle) from the ellipse; and false prints of it. No kernel in it."""
import sys,math,numpy as np
from mut import fitc
def num(x):
    s='%.17g'%x; return (s if '.' in s else s.replace('e','.e') if 'e' in s else s+'.').replace('e','E')
def make(path,lean,u,a=(.9,.9),edit=(None,None),spline=False,tilt=0.,one=False,R=.4,n=241,unc=None):
    c,s=math.cos(lean),math.sin(lean); H=1.6*R*c/s; L=[]
    def e(x): L.append(x); return len(L)+20
    P=lambda p:e("CARTESIAN_POINT('',(%s))"%','.join(map(num,p))); D=lambda p:e("DIRECTION('',(%s))"%','.join(map(num,p)))
    ax=lambda o,n,x:e("AXIS2_PLACEMENT_3D('',#%d,#%d,#%d)"%(P(o),D(n),D(x)))
    on=lambda t:np.stack([R*np.cos(t),R*np.sin(t),H-R*np.cos(t)*c/s],-1)
    n1=np.array([c,0,s])
    def step(t,a):
        n2=np.stack([np.cos(t),np.sin(t),0*t],-1); k=n2@n1; sg=np.where(k>=0,-1.,1.)
        # the vector of the two normals' plane at heights a u and sg a u over the two surfaces
        d=1-k*k; A=(1-k*sg)/d; B=(sg-k)/d
        return a*u*(A[:,None]*n1+B[:,None]*n2)
    def curve(lo,hi,a,edit):
        t=np.linspace(lo,hi,n); x=np.linspace(0,1,n); w=np.clip(np.minimum(x,1-x)/.15,0,1); w=w*w*(3-2*w)
        if edit and edit[0]=='fold':
            b=edit[1]; m=n//2; t=np.r_[t[:m],t[m]+b,t[m]-b,t[m+1:]]; w=np.r_[w[:m],1,1,w[m+1:]]
        if edit and edit[0]=='thrice': t=np.r_[t,t[::-1][1:],t[1:]]; w=np.r_[w,w[::-1][1:],w[1:]]
        if edit and edit[0]=='other': t=np.linspace(lo,hi-2*math.pi if hi>lo else hi+2*math.pi,n)
        if edit and edit[0]=='again': t=np.linspace(lo,hi+2*math.pi,2*n); x=np.linspace(0,1,2*n); w=np.clip(np.minimum(x,1-x)/.15,0,1)
        if edit and edit[0]=='short': t=np.linspace(lo+edit[1]/R,hi,n)
        if edit and edit[0]=='long': t=np.linspace(lo-edit[1]/R,hi,n)
        X=on(t)+step(t,a)*w[:,None]; C=fitc(X)
        if edit and edit[0]=='spike':
            # knots put in close about the middle and one pole moved: a bump of height edit[1] and width edit[2], off both surfaces' tangent
            from rot import insert
            p,U,Q,W=C; m=.5+.37/n; h=edit[2]
            for k in range(-4,5): C=insert(C,m+k*h,1)
            p,U,Q,W=C; g=np.array([U[i+1:i+p+1].mean() for i in range(len(Q))]); i=int(np.argmin(abs(g-m))); tt=lo+(hi-lo)*m
            n2=np.array([math.cos(tt),math.sin(tt),0]); Q=Q.copy(); Q[i]+=edit[1]*{'n':n2,'p':n1,'v':np.cross(n1,n2)/np.linalg.norm(np.cross(n1,n2))}[edit[3]]; C=(p,U,Q,W)
        return C
    def bs(C):
        p,U,Q,W=C; k,m=np.unique(U,return_counts=True); ids=[P(q) for q in Q]
        return e("B_SPLINE_CURVE_WITH_KNOTS('',%d,(%s),.UNSPECIFIED.,.F.,.F.,(%s),(%s),.UNSPECIFIED.)"%(p,','.join('#%d'%i for i in ids),','.join(map(str,m)),','.join(map(num,k))))
    q=math.pi/2; top=[on(np.array(t)) for t in(-q,q)]; bot=[(0,-R,0),(0,R,0)]
    vt=[e("VERTEX_POINT('',#%d)"%P(p)) for p in top]; vb=[e("VERTEX_POINT('',#%d)"%P(p)) for p in bot]
    spans=[(-q,q),(q,3*q)]; Cs=[curve(*s_,a_,ed) for s_,a_,ed in zip(spans,a,edit)]
    ed=lambda i,j,c_:e("EDGE_CURVE('',#%d,#%d,#%d,.T.)"%(i,j,c_))
    E0=ed(vt[0],vt[1],bs(Cs[0])); E1=ed(vt[1],vt[0],bs(Cs[1]))
    ci=e("CIRCLE('',#%d,%s)"%(ax((0,0,0),(0,0,1),(1,0,0)),num(R))); B0=ed(vb[0],vb[1],ci); B1=ed(vb[1],vb[0],ci)
    ln=lambda p:e("LINE('',#%d,#%d)"%(P(p),e("VECTOR('',#%d,1.)"%D((0,0,1))))); V0=ed(vb[0],vt[0],ln(bot[0])); V1=ed(vb[1],vt[1],ln(bot[1]))
    def face(l,s_):
        o=[e("ORIENTED_EDGE('',*,*,#%d,%s)"%(x,'.T.' if g else '.F.')) for x,g in l]
        return e("ADVANCED_FACE('',(#%d),#%d,.T.)"%(e("FACE_OUTER_BOUND('',#%d,.T.)"%e("EDGE_LOOP('',(%s))"%','.join('#%d'%i for i in o))),s_))
    cy=e("CYLINDRICAL_SURFACE('',#%d,%s)"%(ax((0,0,0),(0,0,1),(1,0,0)),num(R)))
    if spline:
        x1=1.3*R; f=lambda x,y,k:P(np.array([x,y,H-x*c/s])+n1*k*tilt*u); G=[f(-x1,-x1,1),f(-x1,x1,-1),f(x1,-x1,-1),f(x1,x1,1)]
        # its normal is d/du x d/dv: x then y
        pl=e("B_SPLINE_SURFACE_WITH_KNOTS('',1,1,((#%d,#%d),(#%d,#%d)),.UNSPECIFIED.,.F.,.F.,.F.,(2,2),(2,2),(0.,1.),(0.,1.),.UNSPECIFIED.)"%tuple(G))
    else: pl=e("PLANE('',#%d)"%ax((0,0,H),n1,(0,1,0)))
    F=[face([(E0,1),(E1,1)],pl),face([(B1,0),(B0,0)],e("PLANE('',#%d)"%ax((0,0,0),(0,0,-1),(1,0,0)))),face([(B0,1),(V1,1),(E0,0),(V0,0)],cy),face([(B1,1),(V0,1),(E1,0),(V1,0)],cy)]
    br=e("MANIFOLD_SOLID_BREP('',#%d)"%e("CLOSED_SHELL('',(%s))"%','.join('#%d'%i for i in F)))
    head="""#1=(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($,.METRE.));
#2=(NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.));
#3=(NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT());
#4=UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(%s),#1,'distance_accuracy_value','');
#5=(GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#4)) GLOBAL_UNIT_ASSIGNED_CONTEXT((#1,#2,#3)) REPRESENTATION_CONTEXT('',''));
#6=CARTESIAN_POINT('',(0.,0.,0.));
#7=AXIS2_PLACEMENT_3D('',#6,$,$);
#8=ADVANCED_BREP_SHAPE_REPRESENTATION('',(#%d,#7),#5);
"""%(num(unc or u),br)
    open(path,'w').write("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\nFILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\nENDSEC;\nDATA;\n"+head+''.join('#%d=%s;\n'%(k+21,s_) for k,s_ in enumerate(L))+"ENDSEC;\nEND-ISO-10303-21;\n")
    # truth by dense sampling: off the plane, off the rod, off the ellipse, in u
    from st import cev
    out=[]
    for C in Cs:
        X=cev(C,np.unique(np.r_[np.linspace(0,1,8001),np.linspace(.5,.5+.8/n,2001)]))[0]; d1=abs((X-[0,0,H])@n1).max(); d2=abs(np.hypot(X[:,0],X[:,1])-R).max()
        tt=np.arctan2(X[:,1],X[:,0])
        for _ in range(30):
            J=np.stack([-R*np.sin(tt),R*np.cos(tt),R*np.sin(tt)*c/s],-1); r=X-on(tt); tt=tt+(r*J).sum(1)/(J*J).sum(1)
        out.append((d1/u,d2/u,np.linalg.norm(X-on(tt),axis=1).max()/u))
    return math.pi*R*R*H,out
if __name__=='__main__':
    o=open('sl/truth.tsv','w')
    def go(name,*k,**q):
        if '-u9' in name: q['n']=481
        v,t=make('sl/%s.step'%name,*k,**q); o.write('sl/%s.step\t%.15e\t%s\n'%(name,v,'\t'.join('%.3g,%.3g,%.3g'%x for x in t)))
    for u,tag in((1e-9,'u9'),(1e-6,'u6')):
        for lean in(.8,.5,.3,.2,.15,.12,.1,.06,.02):
            for a in(0,.5,.9,1.3,3): go('g-%s-l%g-a%g'%(tag,lean,a),lean,u,(a,a))
            go('p-%s-l%g'%(tag,lean),lean,u,(.9,0),spline=True,tilt=.05); go('q-%s-l%g'%(tag,lean),lean,u,(.9,0),spline=True,tilt=.9)
        for lean in(.3,.2):
            for side in(0,1):
                w=lambda x:(x,None) if side==0 else (None,x)
                for b in(3*u,8*u,15*u,100*u,1e-3,1e-2,.05): go('fold-%s-l%g-s%d-%g'%(tag,lean,side,b),lean,u,edit=w(('fold',b/.4)))
                for k in('thrice','other','again'): go('%s-%s-l%g-s%d'%(k,tag,lean,side),lean,u,edit=w((k,)))
                for k in('short','long'):
                    for b in(.5*u,3*u,8*u,12*u,100*u,1e-2): go('%s-%s-l%g-s%d-%g'%(k,tag,lean,side,b),lean,u,edit=w((k,b)))
                for d in'npv':
                    for h in(3*u,30*u,1e-4): 
                        for wd in(1e-3,1e-5,1e-7): go('spike-%s-l%g-s%d-%s%g-w%g'%(tag,lean,side,d,h,wd),lean,u,edit=w(('spike',h,wd,d)))
