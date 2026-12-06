import numpy as np
# X: circle radius rx in z=0, tangent +x at 0, bending -y; short arc |t|<=TX; rulings along dX (off-square k)
# Y: ellipse semi-axes al (x), be (y), tangent +x at 0, bending -y; rulings along dY (square)
rx=1e-5; TX=1e-7/rx
al=4.5e-3; be=0.2; TY=np.arcsin(0.6)
k=0.9e-3
lx,ly=-0.006,0.006
dX=np.array([k,lx,-np.sqrt(1-lx*lx)]); dY=np.array([0,ly,-np.sqrt(1-ly*ly)])
def gX(t): return np.array([rx*np.sin(t), -rx*(1-np.cos(t)),0*t])
def gY(t): return np.array([al*np.sin(t), -be*(1-np.cos(t)),0*t])
def F(p):  # Y's ellipse implicit, after sliding along dY to z=0; also return t',mu
    mu=p[2]/dY[2]; q=p-mu*dY
    # ellipse centre (0,-be): (x/al)^2+((y+be)/be)^2-1
    tprime=np.arctan2(q[0]/al,(q[1]+be)/be)
    return (q[0]/al)**2+((q[1]+be)/be)**2-1, tprime, mu
for L in [0.01,0.5,1,2,3,4,5,6]:
    for t in [-TX,0,TX]:
        p=gX(t)+L*dX
        f,tp,mu=F(p)
        print(f"L={L:5} t={t:+.1e} s={p[0]:+.3e} F={f:+.3e} t'={tp:+.3f} (|t'|<{TY:.3f}) mu={mu:.3f}")

def brentq(f,a,b,xtol=1e-14):
    fa=f(a)
    for _ in range(200):
        m=(a+b)/2; fm=f(m)
        if (fm>0)==(fa>0): a,fa=m,fm
        else: b=m
    return (a+b)/2

# bisect along X's centre ruling (t=0) for F=0, then report the crossing and its transversality
g=lambda L: F(gX(0.0)+L*dX)[0]
L0=brentq(g,2,3,xtol=1e-14)
p=gX(0.0)+L0*dX; f,tp,mu=F(p)
print("crossing at",p,"X:(t=0,L=%.6f)"%L0,"Y:(t'=%.6f,mu=%.6f)"%(tp,mu))
# normals
nX=np.cross(np.array([rx,0,0]),dX); 
tY=np.array([al*np.cos(tp),-be*np.sin(tp),0]); nY=np.cross(tY,dY)
c=abs(nX@nY)/np.linalg.norm(nX)/np.linalg.norm(nY); print("|cos| between normals",c)
for t in [-TX,TX]:
    print("t=%+.1e root L="%t, brentq(lambda L: F(gX(t)+L*dX)[0],2,3,xtol=1e-14))
