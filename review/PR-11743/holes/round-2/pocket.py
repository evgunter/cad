"""Cuts a pocket in a spline wall by text alone: a patch of the wall's own chart, its loop as a second bound, the floor the wall moved inwards, four ruled sides. usage: pocket.py in out face u0 u1 v0 v1 depth [reverse]"""
from mut import *
src,out,face,u0,u1,v0,v1,dep=sys.argv[1:9]; face=int(face); u0,u1,v0,v1,dep=map(float,(u0,u1,v0,v1,dep)); rev=len(sys.argv)>9
f=F(src); a=args(f.r[face]); sid=ref(a[2]); S=f.surf(sid); _,p,q,U,V,P,W=S
def ev(u,v):
    A=basis(p,U,np.atleast_1d(u))[0]; B=basis(q,V,np.atleast_1d(v))[0]; w=np.einsum('ij,ik,jk->i',A,B,W); return np.einsum('ij,ik,jk,jkl->il',A,B,W,P)/w[:,None]
m=((u0+u1)/2,(v0+v1)/2); h=1e-6; n=np.cross(ev(m[0]+h,m[1])[0]-ev(m[0]-h,m[1])[0],ev(m[0],m[1]+h)[0]-ev(m[0],m[1]-h)[0]); n/=np.linalg.norm(n); assert a[3].strip()==".T."
d=-dep*n; s=np.linspace(0,1,31); L=lambda x,y:x+(y-x)*s; K=[u0+0*s,u1+0*s]
C=[ev(u0+0*s,L(v0,v1)),ev(L(u0,u1),v1+0*s),ev(u1+0*s,L(v1,v0)),ev(L(u1,u0),v0+0*s)]
N=[max(f.r)+1]
def add(t): f.r[N[0]]=t; N[0]+=1; return N[0]-1
pt=lambda x:add("CARTESIAN_POINT('',("+",".join(num(c) for c in x)+"))"); vx=lambda x:add(f"VERTEX_POINT('',#{pt(x)})")
def kn(X): k,c=np.unique(X,return_counts=True); return "("+",".join(map(str,c))+")","("+",".join(num(x) for x in k)+")"
def crv(c): k=kn(c[1]); return add(f"B_SPLINE_CURVE_WITH_KNOTS('',{c[0]},({','.join('#%d'%pt(x) for x in c[2])}),.UNSPECIFIED.,.F.,.F.,{k[0]},{k[1]},.UNSPECIFIED.)")
edge=lambda A,B,g:add(f"EDGE_CURVE('',#{A},#{B},#{g},.T.)")
def loop(us): return add("EDGE_LOOP('',("+",".join("#%d"%add(f"ORIENTED_EDGE('',*,*,#{e},.{'T' if t else 'F'}.)") for e,t in us)+"))")
c=[fitc(X) for X in C]; Pv=[vx(X[0]) for X in C]; Qv=[vx(X[0]+d) for X in C]
E_=[edge(Pv[i],Pv[(i+1)%4],crv(c[i])) for i in range(4)]; F_=[edge(Qv[i],Qv[(i+1)%4],crv((3,c[i][1],c[i][2]+d))) for i in range(4)]
def line(A,B):
    w=B-A; l=np.linalg.norm(w); v=add(f"VECTOR('',#{add('DIRECTION(%s,(%s))'%(chr(39)*2,','.join(num(x) for x in w/l)))},1.)"); return add(f"LINE('',#{pt(A)},#{v})")
R=[edge(Pv[i],Qv[i],line(C[i][0],C[i][0]+d)) for i in range(4)]
hole=[(e,True) for e in E_]
if rev: hole=[(e,False) for e in E_[::-1]]
b=add(f"FACE_BOUND('',#{loop(hole)},.T.)"); f.r[face]=f"ADVANCED_FACE('',({a[1].strip()[1:-1]},#{b}),#{sid},.T.)"
ku,kv=kn(U),kn(V); rows=",".join("("+",".join("#%d"%pt(x) for x in r+d)+")" for r in P)
fl=add(f"B_SPLINE_SURFACE_WITH_KNOTS('',{p},{q},({rows}),.UNSPECIFIED.,.F.,.F.,.F.,{ku[0]},{kv[0]},{ku[1]},{kv[1]},.UNSPECIFIED.)")
new=[add(f"ADVANCED_FACE('',(#{add('FACE_OUTER_BOUND(%s,#%d,.T.)'%(chr(39)*2,loop([(e,False) for e in F_[::-1]])))}),#{fl},.T.)")]
for i in range(4):
    k=kn(c[i][1]); rows=",".join("(#%d,#%d)"%(pt(x),pt(x+d)) for x in c[i][2])
    g=add(f"B_SPLINE_SURFACE_WITH_KNOTS('',3,1,({rows}),.UNSPECIFIED.,.F.,.F.,.F.,{k[0]},(2,2),{k[1]},(0.,1.),.UNSPECIFIED.)")
    l=loop([(E_[i],False),(R[i],True),(F_[i],True),(R[(i+1)%4],False)]); new.append(add(f"ADVANCED_FACE('',(#{add('FACE_OUTER_BOUND(%s,#%d,.T.)'%(chr(39)*2,l))}),#{g},.F.)"))
sh=[i for i in f.r if f.kind(i)=="CLOSED_SHELL"][0]; x=args(f.r[sh]); f.r[sh]="CLOSED_SHELL('',("+x[1].strip()[1:-1]+","+",".join("#%d"%i for i in new)+"))"
save(f,out); print(out,"patch",np.linalg.norm(C[0][-1]-C[0][0]),np.linalg.norm(C[1][-1]-C[1][0]))
