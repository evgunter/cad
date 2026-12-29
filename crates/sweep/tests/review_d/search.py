import numpy as np
R=np.random.default_rng(7)
def geo(c,B): return np.sqrt((B+1)**2-(c+1)**2)
def dist(P,c,B):
    zc=geo(c,B); H=zc+.02
    rho=np.hypot(P[:,0],P[:,1]); z=P[:,2]
    dr=rho-c; dz=np.maximum(-z,z-H)
    post=np.where((dr>0)&(dz>0),np.hypot(dr,dz),np.maximum(dr,dz))
    sph=np.sqrt(rho**2+z**2)-B
    # fill window: between post and sphere below ball centre circle, i.e. inside triangle O,(0,zc),(c+1,zc)
    inn=(z<=zc)&(rho<=(c+1)*z/zc)&(rho>=c)&(sph>=0)
    f=np.where(inn,1-np.hypot(rho-c-1,z-zc),9.)
    return np.minimum(np.minimum(post,sph),f)
def pts(c,B,n,rg):
    H=geo(c,B)+.02
    v=rg.normal(size=(n,3)); v*=B/np.linalg.norm(v,axis=1)[:,None]
    t=rg.uniform(0,2*np.pi,n); post=np.c_[c*np.cos(t),c*np.sin(t),H*rg.uniform(0,1,n)]
    s=c*np.sqrt(rg.uniform(0,1,n)); cap=np.c_[s*np.cos(t),s*np.sin(t),0*s+H]
    return np.vstack([v,post,cap])
def frame(v,d):
    c,B,c2,B2,f,f2=v
    x=np.array([c+1-np.cos(f),0,geo(c,B)-np.sin(f)]); n=np.array([np.cos(f),0,np.sin(f)]); y=np.array([0,1.,0]); x=x-d*n
    dq=-np.sin(f2)*n+np.cos(f2)*y; eq=-np.cos(f2)*n-np.sin(f2)*y; mq=np.cross(dq,eq)
    O=x-(c2+1-np.cos(f2))*eq-(geo(c2,B2)-np.sin(f2))*dq
    return O,np.array([eq,mq,dq]),x
def score(v,n,d=0):
    c,B,c2,B2,f,f2=v
    if min(c,c2)<.03 or max(c,c2)>.6 or B<1.2*c or B2<1.2*c2 or max(B,B2)>5: return -9
    if f<.05 or f2<.05 or f>np.arctan2(geo(c,B),c+1)-.05 or f2>np.arctan2(geo(c2,B2),c2+1)-.05: return -9
    for a,g in((c,f),(c2,f2)):
        if np.cos(g)/(a+1-np.cos(g))<1.1: return -9
    rg=np.random.default_rng(3); O,M,_=frame(v,d)
    return min(dist(pts(c2,B2,n,rg)@M+O,c,B).min(), dist((pts(c,B,n,rg)-O)@M.T,c2,B2).min())
if __name__=="__main__":
    top=[]
    for i in range(40000):
        v=np.array([R.uniform(.03,.6),R.uniform(.2,3),R.uniform(.03,.6),R.uniform(.2,3),R.uniform(.05,1),R.uniform(.05,1)]); top.append((score(v,150),tuple(v)))
    top.sort(reverse=True); print(top[:2])
    for s,v in top[:4]:
        v=np.array(v); s=score(v,3000); sg=.05
        for k in range(600):
            w=v+R.normal(0,sg,6); t=score(w,3000)
            if t>s: v,s=w,t
            elif k%100==99: sg*=.7
        print(s,list(map(float,v)),score(v,100000,.01),flush=True)
