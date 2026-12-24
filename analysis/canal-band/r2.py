import io,contextlib
with contextlib.redirect_stdout(io.StringIO()): exec(open('fit.py').read())
for nm,a in (('tee r1',(10,6,1.,1,1)),('hole .5',(10,3,.5,-1,1)),('hole 3.0',(10,3,3.,-1,1)),('near-equal tee 10/9.5 r.3',(10,9.5,.3,1,1))):
  for N in (128,256):
    th=np.arange(N)*tau/N;H0,c0,_,_=net(th,*a);ev=pspline(H0,N);es=pspline(c0,N)
    s=np.tile(np.linspace(0,1,23)[1:-1],N);k=np.repeat(np.arange(N),21);G,_=ev(k,s);cs,_=es(k,s)
    P0,P2,Q,w=G[:,0:3],G[:,3:6],G[:,6:9],G[:,9:]
    cr=((P0+P2)/2-w*Q)/(1-w*w);A=a[0]+a[3]*a[2];B=a[1]+a[4]*a[2]
    def res(c):return max(np.abs(np.hypot(c[:,1],c[:,2])-A).max(),np.abs(np.hypot(c[:,0],c[:,1])-B).max())
    def sec(c):return max(np.abs(np.linalg.norm(((1-v)**2*P0+2*v*(1-v)*Q+v*v*P2)/((1-v)**2+v*v+2*v*(1-v)*w)-c,axis=1)-a[2]).max() for v in np.linspace(0,1,17))
    ang=np.degrees(2*np.arccos(w))
    print(f'{nm:26s} N={N} arc {ang.min():.0f}..{ang.max():.0f} centre residual: rows {res(cr):.1e} own solve {res(cs):.1e}; section: rows {sec(cr):.1e} own {sec(cs):.1e}')
