# same systems, box carried along the path's tangent (skewed), quadratic systems so residual along tangent is exact 2nd order
import re
src=open('k.py').read(); import io,contextlib
with contextlib.redirect_stdout(io.StringIO()): exec(src)
def step(F,J,c,p,hw):
    n=len(c);JC,_=J(c,np.zeros(n),p,0.);Y=np.linalg.inv(JC)
    e=1e-4*max(1,abs(p));dF=(F(c,p+e,0)[0]-F(c,p-e,0)[0])/(2*e)
    v=-Y@dF
    # residual along x=c+v s, p=p+s : maximise over samples of s (quadratic, so the ends)
    res=np.maximum(np.abs(F(c+v*hw,p+hw,0)[0]),np.abs(F(c-v*hw,p-hw,0)[0]))
    Jm=J(c+v*hw,np.zeros(n),p+hw,0.)[0]; Js=np.abs(Jm-JC)   # linear in s
    r=np.abs(Y)@res*2+1e-9
    for _ in range(10):
        JR=Js+J(c,r,p,0.)[1]
        K=np.abs(Y)@res+np.abs(Y)@JR@r
        if np.all(K<r):return True
        r=np.maximum(r*1.3,K*1.1)
    return False
def path2(F,J,sol,p0,p1):
    t=0;h=1.;n=0;tr=0
    while t<1:
        h=min(h,1-t);tr+=1;pm=p0+(p1-p0)*(t+h/2);hw=abs(p1-p0)*h/2
        if step(F,J,sol(pm),pm,hw):t+=h;n+=1;h*=2
        else:
            h/=2
            if h<1e-7:return 'wall',t
    return n,tr
for w in (62,70,80,85,89,89.9):print('apex',w,path2(F,J,sol,60.,float(w)))
for w in (101,105,110,120,150,300):print('bracket',w,path2(FB,JB,solB,100.,float(w)))
