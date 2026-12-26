# checks W2's one box against a certified path, crude interval Krawczyk
import numpy as np
def iv(lo,hi): return (np.minimum(lo,hi),np.maximum(lo,hi))
def krawczyk(F,Jr,c,r,p,pr,tries=8):
    """F(x,p) at centre; Jr(cx,rx,p,pr)->(center,radius) of interval jacobian; F over param width handled by Fr"""
    for _ in range(tries):
        JC,JR=Jr(c,r,p,pr); 
        try: Y=np.linalg.inv(JC)
        except Exception: return False
        fc,fr=F(c,p,pr)
        K=np.abs(Y@fc)+np.abs(Y)@fr+np.abs(Y)@JR@r
        if np.all(K<r): return True
        r=np.maximum(r*1.3,K*1.1)
    return False
# system A: apex at a from (0,0), b from (w,0)
def FA(a,b):
    def F(x,w,wr):
        f=np.array([x[0]**2+x[1]**2-a*a,(x[0]-w)**2+x[1]**2-b*b]); return f,np.array([0,2*abs(x[0]-w)*wr+wr*wr])
    def J(x,r,w,wr):
        C=2*np.array([[x[0],x[1]],[x[0]-w,x[1]]]);R=2*np.array([[r[0],r[1]],[r[0]+wr,r[1]]]);return C,R
    def sol(w): X=(w*w+a*a-b*b)/(2*w);return np.array([X,np.sqrt(a*a-X*X)])
    return F,J,sol
F,J,sol=FA(50,40)
def onebox(F,J,s0,s1,p1):
    c=(s0+s1)/2;r=np.abs(s1-s0)/2*1.05+1e-3
    return krawczyk(F,J,c,r,p1,0.)
def path(F,J,sol,p0,p1):
    t=0;h=1.;n=0;tried=0
    while t<1:
        h=min(h,1-t);tried+=1
        pa=p0+(p1-p0)*t;pb=p0+(p1-p0)*(t+h);c=sol((pa+pb)/2);r=np.maximum(np.abs(sol(pa)-c),np.abs(sol(pb)-c))*1.2+1e-6
        if krawczyk(F,J,c,r,(pa+pb)/2,abs(pb-pa)/2): t+=h;n+=1;h*=2
        else:
            h/=2
            if h<1e-7:return('wall',t,n,tried)
    return n,tried
for w in (62,65,70,75,80,85,89,89.9): print('apex w 60->',w,'onebox',onebox(F,J,sol(60.),sol(float(w)),float(w)),'path',path(F,J,sol,60.,float(w)))
# system B: slanted edge from (0,0) to (w,h); hole centre at signed distance d from the edge and distance e from its far end.
# unknowns: far end (u,v), hole (x,y); u=w, v=h, dist to line (normalised by length var) 
h=30.;d=10.;e=15.
def solB(w):
    L=np.hypot(w,h);t=np.array([w,h])/L;n=np.array([-t[1],t[0]]);s=np.sqrt(e*e-d*d);q=np.array([w,h])-s*t+d*n;return np.array([w,h,q[0],q[1],L])
def FB(x,w,wr):
    u,v,X,Y,L=x
    return np.array([u-w,v-h,u*Y-v*X-d*L,(X-u)**2+(Y-v)**2-e*e,u*u+v*v-L*L]),np.array([wr,0,0,0,0.])
def JB(x,r,w,wr):
    f=lambda x:np.array([[1,0,0,0,0],[0,1,0,0,0],[x[3],-x[2],-x[1],x[0],-d],[-2*(x[2]-x[0]),-2*(x[3]-x[1]),2*(x[2]-x[0]),2*(x[3]-x[1]),0],[2*x[0],2*x[1],0,0,-2*x[4]]],float)
    R=np.array([[0]*5,[0]*5,[r[3],r[2],r[1],r[0],0],[2*(r[2]+r[0]),2*(r[3]+r[1]),2*(r[2]+r[0]),2*(r[3]+r[1]),0],[2*r[0],2*r[1],0,0,2*r[4]]])
    return f(x),R
for w in (101,102,105,110,120,150): print('bracket w 100->',w,'onebox',onebox(FB,JB,solB(100.),solB(float(w)),float(w)),'path',path(FB,JB,solB,100.,float(w)))
