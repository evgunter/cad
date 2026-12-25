from mpmath import mp, mpf, sin, cos, tan, pi, sqrt, asin
mp.dps=40
eps=mpf('1e-9'); K=10
def dot(a,b): return sum(x*y for x,y in zip(a,b))
def sub(a,b): return [x-y for x,y in zip(a,b)]
def add(a,b): return [x+y for x,y in zip(a,b)]
def mul(a,s): return [x*s for x in a]
def cross(a,b): return [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
def norm(a): return sqrt(dot(a,a))
def verdict(s): return 'reads' if s<=eps else ('undecided' if s<K*eps else 'not parallel')
print("cap 10mm sq inner, wall outer: spread/eps", mpf('.01')*mpf('4.1e-8')/eps, "diag", mpf('.01')*sqrt(2)*mpf('4.1e-8')/eps)
print("wall that reads both ways up to", eps/mpf('4.1e-8'),'m; not parallel past',10*eps/mpf('4.1e-8'))
# disc r under lean about own centre / plate
def discspread(r,l): return 2*r*sin(l)
for name,w in [("disc/plate 0.1 wide",mpf('.1')),("1 mm plate",mpf('.001')),("boss 10mm",mpf('.01')),("beam 2 m",mpf(2))]:
  print(name,"largest lean read (eps/m):",1/w," not parallel past",10/w)
# lean derivative of mean offset vs rim
h=mpf('1e-9')
def off(theta,x): # plate through (0,0,z0) leaned about y through its middle; outer = plate, inner= disc pt x on z=0
  n=[sin(theta),0,cos(theta)]; o=[0,0,mpf('.005')]; return dot(sub([x,0,0],o),n)
for x in [0,mpf('.05'),mpf('-.05')]: print("d off/d lean mm/rad at x",x,(off(h,x)-off(-h,x))/(2*h)*1000)
# mean over square of outer/inner directions: axes
def closest(oa,da,ob,db):
  w=sub(oa,ob);a=1;b=dot(da,db);d=dot(da,w);e=dot(db,w);D=1-b*b
  s=(b*e-d)/D;t=(e-b*d)/D
  return s,t,norm(sub(add(oa,mul(da,s)),add(ob,mul(db,t))))
def cylwin(o,d,l0,l1,r,u): # projection of cylinder face onto unit u about origin 0
  c0=dot(add(o,mul(d,l0)),u);c1=dot(add(o,mul(d,l1)),u);k=r*sqrt(max(mpf(0),1-dot(d,u)**2))
  return min(c0,c1)-k,max(c0,c1)+k
def pair(name,A,B):
  (oa,da,a0,a1,ra),(ob,db,b0,b1,rb)=A,B
  s,t,dist=closest(oa,da,ob,db)
  res=[]
  for (o,d,p) in ((oa,da,s),(ob,db,t)):
    w1=cylwin(oa,da,a0,a1,ra,d);w2=cylwin(ob,db,b0,b1,rb,d);lo=min(w1[0],w2[0])-dot(o,d);hi=max(w1[1],w2[1])-dot(o,d)
    res.append((lo<=p<=hi,mp.nstr(p,6),mp.nstr(lo,5),mp.nstr(hi,5)))
  W=max(float(r[3])-float(r[2]) for r in res)
  print(name,"sin*W/eps",mp.nstr(norm(cross(da,db))*W/eps,5),"line distance",mp.nstr(dist,5),res)
z=[0,0,mpf(1)]
def lean(t): return [-sin(t),0,cos(t)]
O=[0,0,0];R=mpf('.002');L=mpf('.05')
pair("leaning 1e-6",(O,z,0,L,R),([mpf('.01'),0,0],lean(mpf('1e-6')),0,L,R))
pair("lean 1 deg",(O,z,0,L,R),([mpf('.01'),0,0],lean(pi/180),0,L,R))
pair("cross mid",(O,z,0,L,R),([mpf('.025'),0,0],lean(pi/4),0,L,R))
pair("cross 1mm off",(O,z,0,L,R),([mpf('.025'),mpf('.001'),0],lean(pi/4),0,L,R))
pair("T joint, branch from r",(O,z,-mpf('.1'),mpf('.1'),mpf('.02')),(O,[1,0,0],mpf('.02'),mpf('.1'),mpf('.01')))
pair("elbow legs 90",(O,z,mpf('.05'),mpf('.2'),mpf('.01')),(O,[1,0,0],mpf('.05'),mpf('.2'),mpf('.01')))
t=pi*3/4
pair("elbow 45 turn",(O,z,mpf('.05'),mpf('.2'),mpf('.01')),(O,[sin(t),0,cos(t)],mpf('.05'),mpf('.2'),mpf('.01')))
t=pi/3
pair("truss 60 cut back 100",(O,z,mpf('.1'),mpf('1'),mpf('.02')),(O,[sin(t),0,cos(t)],mpf('.1'),mpf(1),mpf('.02')))
