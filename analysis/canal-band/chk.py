import numpy as np
# main cylinder axis x, radius R1; branch axis z, radius R2. (units mm)
def spine(Ra, Rb, th):
    # centre on branch offset cyl: (Rb cos th, Rb sin th, z), on main offset: y^2+z^2=Ra^2
    y = Rb*np.sin(th); z = np.sqrt(Ra**2 - y**2)
    return np.stack([Rb*np.cos(th), y, z], -1)
def run(R1, R2, r, sa, sb, name):
    Ra, Rb = R1 + sa*r, R2 + sb*r
    th = np.linspace(0, 2*np.pi, 200001)
    c = spine(Ra, Rb, th)
    d1 = np.gradient(c, th, axis=0); d2 = np.gradient(d1, th, axis=0)
    kap = np.linalg.norm(np.cross(d1, d2), axis=1)/np.linalg.norm(d1, axis=1)**3
    # normals at the centre (unit, outward from each axis)
    na = c*[0,1,1]; na /= np.linalg.norm(na,axis=1)[:,None]
    nb = c*[1,1,0]; nb /= np.linalg.norm(nb,axis=1)[:,None]
    fa = c - sa*r*na; fb = c - sb*r*nb   # contacts
    w = np.linalg.norm(fa-fb,axis=1)
    ang = np.degrees(np.arccos(np.clip((na*nb).sum(1)*sa*sb,-1,1)))
    # pipe regularity over the arc: 1 - r*kappa*(N.e) for e between the two contact directions
    t = d1/np.linalg.norm(d1,axis=1)[:,None]
    kv = (d2 - (d2*t).sum(1)[:,None]*t)/ (np.linalg.norm(d1,axis=1)**2)[:,None]  # curvature vector
    worst = 1
    for lam in np.linspace(0,1,21):
        e = (1-lam)*(-sa*na) + lam*(-sb*nb); e /= np.linalg.norm(e,axis=1)[:,None]
        worst = min(worst, (1 - r*(kv*e).sum(1))[5:-5].min())
    print(f"{name}: spine kappa max {kap[5:-5].max():.4f}/mm, band chord min {w.min():.4f} max {w.max():.4f} mm, "
          f"angle between contact normals {ang.min():.1f}..{ang.max():.1f} deg, pipe regularity min {worst:.4f}")
    return c, fa, fb, na, nb
run(10,6,1,+1,+1,"tee concave r=1")
run(10,3,0.5,-1,+1,"cross-hole convex r=.5")
run(10,3,3.4,-1,+1,"cross-hole r=3.4 (Ra-Rb=0.2)")
# fit feasibility: cubic interpolation error of the band for the tee, vs spans
R1,R2,r=10,6,1
def band(th, v):
    Ra,Rb=R1+r,R2+r
    c=spine(Ra,Rb,th); na=c*[0,1,1]; na/=np.linalg.norm(na,axis=-1)[...,None]
    nb=c*[1,1,0]; nb/=np.linalg.norm(nb,axis=-1)[...,None]
    ea,eb=-na,-nb; om=np.arccos((ea*eb).sum(-1))[...,None]
    e=(np.sin((1-v)*om)*ea+np.sin(v*om)*eb)/np.sin(om)
    return c+r*e

def lag_err(f, a, b, n):
    # local cubic Lagrange on uniform knots (same order as a cubic spline interpolant)
    h=(b-a)/n; worst=0
    for k in np.linspace(1,n-3,7).astype(int):
        xs=a+h*np.arange(k-1,k+3); ys=f(xs)
        xq=np.linspace(xs[1],xs[2],17); yq=f(xq)
        est=np.zeros_like(yq)
        for i in range(4):
            L=np.ones_like(xq)
            for j in range(4):
                if i!=j: L*= (xq-xs[j])/(xs[i]-xs[j])
            est+=L[:,None]*ys[i]
        worst=max(worst,np.abs(est-yq).max())
    return worst
for n in (64,128,256,512,1024):
    print("u spans",n,"cubic err mm",max(lag_err(lambda t:band(t,np.array([v])),0,2*np.pi,n) for v in (0,.5,1)))
for n in (4,8,16,32,64):
    print("v spans",n,"cubic err mm",lag_err(lambda x:np.array([band(np.array([0.7]),np.array([q]))[0] for q in x]),0,1,n))
