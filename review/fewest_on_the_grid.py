exec(open('bound_search.py').read().split("random.seed")[0])
# true uniform-lattice optimum: (star) at the cells' real centre latitudes
def okc(a,c,lo,V,nu,nv,U,d):
    hu=U/nu;hv=V/nv
    if hu>=pi: return False
    P=1-cos(hv/2);Q=tan(hu/2)**2/2
    return all(s(a,c,cos(m)**2)*(P+cos(m)**2*Q)<=d*(1+1e-12) for m in [lo+hv*(k+.5) for k in range(nv)])
def fmin(a,c,lo,hi,poles,d,U):
    b=None
    for nv in range(cnt(hi-lo,CAP),4000):
        if b and tris(cnt(U,CAP),nv,poles)>b[0]: break
        # smallest nu by bisection
        L=cnt(U,CAP);H=100000
        if not okc(a,c,lo,hi-lo,H,nv,U,d): continue
        while L<H:
            M=(L+H)//2
            if okc(a,c,lo,hi-lo,M,nv,U,d): H=M
            else: L=M+1
        t=tris(L,nv,poles)
        if b is None or t<b[0]: b=(t,L,nv)
    return b
for (a,c) in [(1,1),(1,2),(1,10),(1,100),(10,1),(100,1)]:
  for lo,hi,poles in [(-pi/2,pi/2,2),(0,pi/2,1),(1.2,pi/2,1)]:
    for part in (.1,.03,.01,.001):
      d=part*min(a,c); near=1 if lo<=0 else cos(lo)
      hu,hv,_=steps(d,a,c,near,cos(max(-lo,hi)))
      nu,nv=cnt(2*pi,hu),cnt(hi-lo,hv); t=tris(nu,nv,poles); b=fmin(a,c,lo,hi,poles,d,2*pi)
      print(a,c,round(lo,2),part,"lane",t,(nu,nv),"best on the grid",b,round(t/b[0],2))
