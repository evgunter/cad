# Least distance from one wall to the other, off their shared edge, sampled:
# geometry written out here, nothing asked of the kernel.
import numpy as np, math, cmath
eps=1e-9
src=open('/tmp/claude-0/s/796588781816/scratchpad/truth.py').read().split('eps=1e-9')[0]; exec(src)
def lineWall(S):
    L0,L1=S[0][0],S[1][0]
    return lambda t,v:np.stack([t*((1-v)*L0.real+v*L1.real),t*((1-v)*L0.imag+v*L1.imag),v],-1)
def arcWall(S,k):
    C0,C1=S[0][1],S[1][1]; be=2*math.atan(k)
    def f(u,v):   # u in [0,1]: angle fraction along the arc
        C=(1-v)*C0+v*C1; th=2*be*u; w=C*np.exp(-1j*be)/(2*math.sin(be))*(np.sin(th)+1j*2*np.sin(th/2)**2)
        return np.stack([w.real,w.imag,v],-1)
    return f
for k,g in ((.2,100),(.2,30),(.05,100),(.05,30)):
    R=1/(2*math.sin(2*math.atan(k))); S,(v0,o)=horn(k,math.sqrt(2*g*eps/R))
    A,B=arcWall(S,k),lineWall(S)
    us=np.geomspace(1e-9,1,1500); vs=np.unique(np.concatenate([np.linspace(0,1,401),np.clip(v0+np.linspace(-.01,.01,401),0,1)]))
    U,V=[x.ravel() for x in np.meshgrid(us,vs)]
    P=A(U,V); s=np.hypot(P[:,0],P[:,1])
    t=s/np.hypot(*B(np.ones_like(V),V)[:,:2].T); v=V.copy()
    for _ in range(30):   # Gauss-Newton onto the line wall, clamped to it
        Q=B(t,v); bt=B(np.ones_like(t),v)*[1,1,0]; d=B(t,np.ones_like(t))-B(t,np.zeros_like(t))
        r=P-Q; a,b,c=(bt*bt).sum(1),(bt*d).sum(1),(d*d).sum(1); e,f=(r*bt).sum(1),(r*d).sum(1); D=a*c-b*b
        t=np.clip(t+(c*e-b*f)/D,0,1); v=np.clip(v+(a*f-b*e)/D,0,1)
    r=P-B(t,v); dist=np.sqrt((r*r).sum(1)); q=dist/s; i=q.argmin()
    # signed side: the arc must be on one side of the line's direction at its own height
    L=(1-V)*S[0][0]+V*S[1][0]; side=((P[:,0]+1j*P[:,1])*np.conj(L)/abs(L)).imag
    far=s>1e-3; j=np.where(far)[0][dist[far].argmin()]
    print(f"horn{k} g={g}: opening at the least {o:.3e} rad; least distance/run off the edge {q[i]:.3e} at run {s[i]:.1e}, height {V[i]:.3f}; least side {(side/s).min():+.3e}; least distance past 1 mm: {dist[j]/eps:.0f} eps")
# the revolved tip: radius 1 at y=0 to 16 eps at y=1, halved at the angles 0 and pi
r0=16*eps
th=np.linspace(0,math.pi,721)[1:-1]; y=1-np.concatenate([[0],np.geomspace(1e-10,1,1200)])
T,Y=[x.ravel() for x in np.meshgrid(th,y)]
rad=lambda h:1-h*(1-r0)
best=9;m=9
H=1-Y; rr=r0+H*(1-r0)
# nearest on the other half: brute over its angle, the ring at every height near
for dphi in np.linspace(math.pi,2*math.pi,181):
    # distance to the meridian line at dphi (from (r0,h=0) to (1,h=1)), in 3-D
    dx,dy=math.cos(dphi),math.sin(dphi); px,pz,ph=rr*np.cos(T),rr*np.sin(T),H
    e=np.array([dx*(1-r0),dy*(1-r0),1.0]); w=[px-r0*dx,pz-r0*dy,ph]
    tt=np.clip((w[0]*e[0]+w[1]*e[1]+w[2])/(e@e),0,1)
    d=np.sqrt(sum((w[n]-tt*e[n])**2 for n in range(3)))
    seam=2*rr*np.sin(np.minimum(T,math.pi-T)/2); m=min(m,(d/seam).min())
    mid=(T>math.pi/4)&(T<3*math.pi/4)
    if 1.25*math.pi<=dphi<=1.75*math.pi: best=min(best,d[mid].min())
print(f"rev-tip w=1.6: least distance/run off the seams {m:.3f}; between the halves' middles {best/eps:.1f} eps (band 10)")
