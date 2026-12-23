import numpy as np,re
exec(open('probes/torus-reflex/near.py').read().split("def piece")[0].split("E'\n")[-1])
def prism(name,o,d,pts,roll,t0=-1.,t1=1.):
    d=np.array(d,float);d/=np.linalg.norm(d);u0=np.cross(d,[0,1,0]);u0/=np.linalg.norm(u0);v0=np.cross(d,u0)
    c,s=np.cos(np.radians(roll)),np.sin(np.radians(roll));u=u0*c+v0*s;v=np.cross(d,u)
    P=[np.array(o)+x*u+y*v for x,y in pts];n=len(P);out=[];pa=[]
    for i in range(n):
        a=P[i-1]-P[i];b=P[(i+1)%n]-P[i]
        f=lambda t:psi(P[i]+t*d);ts=np.linspace(t0,t1,3001)
        for k in range(3000):
            if f(ts[k])*f(ts[k+1])<0:
                t=bis(f,ts[k],ts[k+1]);V=P[i]+t*d;N=grad(V);N/=np.linalg.norm(N)
                pr=lambda w:(w-d*(w@N)/(d@N))
                e1,e2=pr(a),pr(b);e1/=np.linalg.norm(e1);e2/=np.linalg.norm(e2)
                out.append(360-np.degrees(np.arccos(e1@e2)))
                dd=-d*np.sign(d@N);pa+=[np.degrees(np.arccos(e1@dd)),np.degrees(np.arccos(e2@dd))]
    print(name,"torus corners",np.round(sorted(out),1),"partner corners",np.round(sorted(pa),1))
sq=lambda h:[(-h,-h),(h,-h),(h,h),(-h,h)]
tri=lambda h,a:[(0,0),(h,0),(h*np.cos(np.radians(a)),h*np.sin(np.radians(a)))]
o=(0,.25,2.);ob=(.35,.3,1.)
prism("big",o,(0,.3,1),sq(.05),0);prism("roll",o,ob,sq(.03),20);prism("tri60",o,ob,tri(.08,60),10);prism("tri20",o,ob,tri(.1,20),10);prism("tri130",o,ob,tri(.05,130),10)
prism("cap",(.05,.47,2.),(.2,1,.7),tri(.3,50),15,0,1)
