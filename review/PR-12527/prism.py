"""A sound prism of plane sides, whose one short side is stated on a spline that crosses itself beside it, outside the body."""
import numpy as np, sys
from mut import num
from st import cev
def prism(path,C,ta,tb,u,H=.3,W=.5,flip=False):
    L=[]
    def e(x): L.append(x); return len(L)+20
    n_=lambda x: num(x) if '.' in num(x) else num(x).replace('E','.E') if 'E' in num(x) else num(x)+'.'
    P=lambda p:e("CARTESIAN_POINT('',(%s))"%','.join(map(n_,p))); D=lambda p:e("DIRECTION('',(%s))"%','.join(map(n_,p)))
    ax=lambda o,n,x:e("AXIS2_PLACEMENT_3D('',#%d,#%d,#%d)"%(P(o),D(n),D(x)))
    A,B=cev(C,np.array([ta,tb]))[0]; d=(B-A)/np.linalg.norm(B-A); q=np.array([-d[1],d[0],0])*(-1 if flip else 1); s=1 if not flip else -1
    V=[A,B,B+W*q+.4*d,A+W*q-.4*d]; z=np.array([0,0,H])
    v0=[e("VERTEX_POINT('',#%d)"%P(p)) for p in V]; v1=[e("VERTEX_POINT('',#%d)"%P(p+z)) for p in V]
    def line(i,j,p,r): w=r-p; return e("EDGE_CURVE('',#%d,#%d,#%d,.T.)"%(i,j,e("LINE('',#%d,#%d)"%(P(p),e("VECTOR('',#%d,1.)"%D(w/np.linalg.norm(w)))))))
    def sp(h):
        p,U,Q,w=C[:4]; k,m=np.unique(U,return_counts=True); ids=[P(x+h) for x in Q]
        return e("B_SPLINE_CURVE_WITH_KNOTS('',%d,(%s),.UNSPECIFIED.,.F.,.F.,(%s),(%s),.UNSPECIFIED.)"%(p,','.join('#%d'%i for i in ids),','.join(map(str,m)),','.join(map(n_,k))))
    b=[];t=[];up=[]
    for i in range(4):
        j=(i+1)%4
        if i==0: b.append(e("EDGE_CURVE('',#%d,#%d,#%d,.T.)"%(v0[0],v0[1],sp(0*z)))); t.append(e("EDGE_CURVE('',#%d,#%d,#%d,.T.)"%(v1[0],v1[1],sp(z))))
        else: b.append(line(v0[i],v0[j],V[i],V[j])); t.append(line(v1[i],v1[j],V[i]+z,V[j]+z))
        up.append(line(v0[i],v1[i],V[i],V[i]+z))
    def face(l,o,n,x):
        oe=[e("ORIENTED_EDGE('',*,*,#%d,%s)"%(a,'.T.' if g else '.F.')) for a,g in l]
        return e("ADVANCED_FACE('',(#%d),#%d,.T.)"%(e("FACE_OUTER_BOUND('',#%d,.T.)"%e("EDGE_LOOP('',(%s))"%','.join('#%d'%i for i in oe))),e("PLANE('',#%d)"%ax(o,n,x))))
    F=[]
    rev=lambda l:[(a,not g) for a,g in l[::-1]]
    fl=(lambda l:l) if s>0 else rev
    F.append(face(fl([(b[i],False) for i in(3,2,1,0)]),A,(0,0,-1),d)); F.append(face(fl([(t[i],True) for i in range(4)]),A+z,(0,0,1),d))
    for i in range(4):
        j=(i+1)%4; w=(V[j]-V[i]); w=w/np.linalg.norm(w); F.append(face(fl([(b[i],True),(up[j],True),(t[i],False),(up[i],False)]),V[i],s*np.cross(w,[0,0,1]),w))
    br=e("MANIFOLD_SOLID_BREP('',#%d)"%e("CLOSED_SHELL('',(%s))"%','.join('#%d'%i for i in F)))
    head=open('g-u6-l0.3-a0.5.step').read().split('DATA;')[1]; import re
    hd=re.search(r"\n(#1=.*?)#8=",head,re.S)[1]; hd=re.sub(r"LENGTH_MEASURE\([^)]*\)","LENGTH_MEASURE(%s)"%n_(u),hd)+"#8=ADVANCED_BREP_SHAPE_REPRESENTATION('',(#%d,#7),#5);\n"%br
    pre=open('g-u6-l0.3-a0.5.step').read().split('DATA;')[0]
    open(path,'w').write(pre+"DATA;\n"+hd+''.join('#%d=%s;\n'%(k+21,x) for k,x in enumerate(L))+"ENDSEC;\nEND-ISO-10303-21;\n")
    X=np.array(V)[:,:2]; return abs(sum(X[i][0]*X[(i+1)%4][1]-X[i][1]*X[(i+1)%4][0] for i in range(4)))/2*H
if __name__=='__main__':
    import os; os.makedirs("tpf",exist_ok=True)
    t=open('tp.py').read(); u=1e-6; i=t.index("C=loop()"); j=t.index("put('cross-in',C"); k=t.index("def loop"); g=dict(np=np); 
    from st import cev
    exec("dens=lambda C,ts:cev(C,np.atleast_1d(np.asarray(ts,float)))[0]\n"+t[k:i]+t[i:j],globals())
    for st in(.3,2.):
        for Lg in(2,3,5,7,9,15,1000):
            for w,(x,y) in dict(out2=(b+st*u/sp,b+(st+Lg)*u/sp),out1=(a+st*u/sp,a+(st+Lg)*u/sp),in1=(a-(st+Lg)*u/sp,a-st*u/sp),in2=(b-(st+Lg)*u/sp,b-st*u/sp)).items():
                for fl in(0,1): print('tpf/%s-b%g-L%g-f%d.step'%(w,st,Lg,fl),prism('tpf/%s-b%g-L%g-f%d.step'%(w,st,Lg,fl),C,x,y,u,flip=bool(fl)),sep='\t')
