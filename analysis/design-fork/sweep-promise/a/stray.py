# Reproduces the kernel's station sweep: uniform params, averaged knots, global interpolation of
# C(v)+F(v)P, F by double reflection; compares with the rigid sweep (RMF finely integrated).
import numpy as np
def averaged(par,p):
    n=len(par); k=[par[0]]*(p+1)
    for j in range(1,n-p): k.append(sum(par[j:j+p])/p)
    return np.array(k+[par[-1]]*(p+1))
def basis(k,p,x,der=0):
    x=np.atleast_1d(x); n=len(k)-p-1
    N=np.zeros((len(x),len(k)-1))
    s=np.clip(np.searchsorted(k,x,side='right')-1,p,n-1); N[np.arange(len(x)),s]=1
    for d in range(1,p+1):
        if der and d==p: # derivative from degree p-1
            M=np.zeros((len(x),n))
            for i in range(n):
                a=k[i+p]-k[i]; b=k[i+p+1]-k[i+1]
                M[:,i]=p*((N[:,i]/a if a>0 else 0)-(N[:,i+1]/b if b>0 else 0))
            return M
        M=np.zeros_like(N)
        for i in range(len(k)-1-d):
            a=k[i+d]-k[i]; b=k[i+d+1]-k[i+1]
            M[:,i]=((x-k[i])/a*N[:,i] if a>0 else 0)+((k[i+d+1]-x)/b*N[:,i+1] if b>0 else 0)
        N=M
    return N[:,:n]
def rmf(C,T,vs,r0):
    r=[r0]; 
    for i in range(len(vs)-1):
        c=C[i+1]-C[i]; cc=c@c; rl=r[-1]-2/cc*(c@r[-1])*c; tl=T[i]-2/cc*(c@T[i])*c
        w=T[i+1]-tl; ww=w@w; rn=rl-(2/ww*(w@rl)*w if ww>0 else 0); r.append(rn)
    return np.array(r)
def study(path,r0,offs,n,p,sub=200):
    # dense grid containing the stations
    m=(n-1)*sub; v=np.linspace(0,1,m+1); C,T=path(v)
    R=rmf(C,T,v,r0); B=np.cross(T,R)
    vi=v[::sub]; Ri=rmf(C[::sub],T[::sub],vi,r0); Bi=np.cross(T[::sub],Ri)
    k=averaged(vi,p); A=basis(k,p,vi); E=basis(k,p,v); D=basis(k,p,np.array([0.0]),1)
    out=[]
    for (a,b) in offs:
        true=C+a*R+b*B; Q=np.linalg.solve(A,C[::sub]+a*Ri+b*Bi); S=E@Q
        # distance to the swept curve of that section point, nearest over the dense polyline neighbourhood
        idx=np.arange(m+1); best=np.full(m+1,np.inf); w=min(sub,m)
        for sh in range(-w,w+1,1):
            j=np.clip(idx+sh,0,m-1); a0=true[j]; e=true[j+1]-a0
            t=np.clip(np.einsum('ij,ij->i',S-a0,e)/np.einsum('ij,ij->i',e,e),0,1)
            best=np.minimum(best,np.linalg.norm(S-a0-t[:,None]*e,axis=1))
        d=(D@Q)[0]; lean=np.degrees(np.arccos(np.clip(d@T[0]/np.linalg.norm(d),-1,1)))
        out.append((best.max(),lean))
    return out
def klein(v):
    R=1.2; s=v*4  # quarter arcs, rational parameter within each as the bottle's spine
    C=np.zeros((len(v),3));T=np.zeros((len(v),3)); w=np.sqrt(.5)
    q=np.minimum(s.astype(int),3); u=s-q
    den=(1-u)**2+2*w*u*(1-u)+u*u; c=((1-u)**2+w*2*u*(1-u))/den; sn=(u*u+2*w*u*(1-u))/den
    a=np.arctan2(sn,c)
    up=q<3; th=np.where(up,np.pi-(q*np.pi/2+a),0)
    C[up]=np.c_[R+R*np.cos(th),0*th,R*np.sin(th)][up]; T[up]=np.c_[np.sin(th),0*th,-np.cos(th)][up]
    # last quarter: centre (R,-2R) from (R,-R) to (0,-2R), turning the other way
    ph=np.pi/2+a; C[~up]=np.c_[R+R*np.cos(ph),0*ph,-2*R+R*np.sin(ph)][~up]; T[~up]=np.c_[-np.sin(ph),0*ph,np.cos(ph)][~up]
    return C,T
def cubic(v):
    t=2*v-1; A,B,G=2.2,1.3,1.5
    C=np.c_[A*t,B*t*t,G*t**3]; T=np.c_[A+0*t,2*B*t,3*G*t*t]; return C,T/np.linalg.norm(T,axis=1)[:,None]
def coil(v):
    R,P,N=.14,.08,6; a=2*np.pi*N*v; C=np.c_[R*np.cos(a),R*np.sin(a),P*N*v]
    T=np.c_[-R*np.sin(a),R*np.cos(a),0*a+P/(2*np.pi)]; return C,T/np.linalg.norm(T,axis=1)[:,None]
def elbow(v):
    w=np.sqrt(.5);u=v;den=(1-u)**2+2*w*u*(1-u)+u*u;c=((1-u)**2+w*2*u*(1-u))/den;s=(u*u+2*w*u*(1-u))/den
    return np.c_[1-c,0*v,s],np.c_[s,0*v,c]
def start(path):
    T=path(np.array([0.,1e-9]))[1][0]; h=np.array([0,1.,0]) if abs(T[1])<.9 else np.array([1.,0,0])
    r=h-(h@T)*T; return r/np.linalg.norm(r)
if __name__=='__main__':
    def ring(r): return [(0,0),(r,0),(-r,0),(0,r),(0,-r)]
    for name,path,offs,cases in [
      ('klein R1.2',klein,ring(.275),[(9,2),(13,2),(13,3),(17,3),(33,3),(65,3)]),
      ('twisted duct',cubic,[(0,0),(.25,.25),(-.25,.25),(.25,-.25),(-.25,-.25)],[(17,3)]),
      ('coil 32/turn',coil,[(0,0),(.025,.025),(-.025,-.025),(.025,-.025),(-.025,.025)],[(193,3)]),
      ('elbow',elbow,[(0,0),(.25,.25),(-.25,-.25)],[(9,3)])]:
        for n,p in cases:
            o=study(path,start(path),offs,n,p,100 if n<100 else 24)
            print(f'{name:14s} n={n:4d} p={p} centre {o[0][0]*1e3:.4g} mm lean {o[0][1]:.3g} deg | worst section point {max(x[0] for x in o)*1e3:.4g} mm')
