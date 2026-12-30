import numpy as np
t=1.0;h=0.0025
xs=np.arange(-1.2,4,h)+h/2; ys=np.arange(-3,0,h)+h/2
X,Y=np.meshgrid(xs,ys)
def mat(a,c,rule,kind='ch'):
    a=np.radians(a); up=np.array([np.sin(a),np.cos(a)]); n=np.array([np.cos(a),-np.sin(a)])
    d=lambda Q,m:(X-Q[0])*m[0]+(Y-Q[1])*m[1]
    ds=d((0,0),n); B=ds>=0
    D=-c*up; E=np.array([c,0.])
    if c==0:
        S=B&(ds<=t)
        if rule in'VEP': S&=d((0,0),up)<=0
        if rule=='M': S&=ds<=-Y
        return S
    walls=[]
    if kind=='ch':
        u=(E-D)/np.linalg.norm(E-D); m=np.array([u[1],-u[0]]); dc=d(D,m); B&=dc>=0
        C=B&(dc<=t)
        if rule in'VEP': C&=d(E,u)<=0
        if rule=='M': C&=dc<=-Y
    else: # round tangent at D and E
        # centre: below E, at distance r from the side
        r=c*np.tan((np.pi/2+a)/2); O=np.array([c,-r])
        R=np.hypot(X-O[0],Y-O[1]); sec=(X<=c)&(d(D,up)>=0)
        B&=~(sec&(R>r)); C=B&sec&(r-R<=t)
    S=B&(ds<=t)
    if rule=='V': S&=d((0,0),up)<=0
    if rule=='E': S&=d(D,up)<=0
    if rule=='P': S&=d(E,u)<=0
    if rule=='M': S&=ds<=-Y
    return S|C
if __name__=='__main__':
  for kind in('ch','rd'):
    for a in(-20,0,10,20):
      print(kind,'lean in',a,'(area by which the wall differs from the one with no chamfer, t=1)')
      for rule in ('PEFVM' if kind=='ch' else 'EFV'):
        z=mat(a,0,'V' if rule in'FEP' else rule)
        print('  ',rule,[round(float((mat(a,c,rule,kind)^z).sum()*h*h),3) for c in(.01,.05,.1,.2,.3,.4,.6,.8,.95,1.05,1.3)])
  # section at leg .4, inner boundary sample: extent of material in x at heights
  for rule in'PEVFM':
    m=mat(0,.4,rule); print(rule,[(round(-y,2),[round(float(v),2) for v in (xs[np.where(m[int((y+3)/h)])[0][[0,-1]]])]) for y in(-.02,-.2,-.38,-.42,-.55,-.65,-.7,-.75,-.85)])
