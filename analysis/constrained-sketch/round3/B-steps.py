# Rough-draw test with the unknowns as numbers in steps (tangent joints constructed by the step).
# Newton homotopy: F(x) - (1-t) F(x0) = 0, t: 0 -> 1.  No proof; counts where it arrives.
import numpy as np, sys
rng = np.random.default_rng(7)
def perp(d): return np.array([-d[1], d[0]])
def unit(v): return v/np.linalg.norm(v)
def arc_end(p, d, q):
    """arc leaving p along unit d, ending at q: signed radius (left +), end tangent."""
    ch = q-p; n = perp(d)
    rho = ch@ch/(2*(n@ch))
    u = unit(ch); t = 2*(d@u)*u-d
    return rho, t
def cross(a,b): return a[0]*b[1]-a[1]*b[0]

def slot(x, signed=True):
    W,L,G,H = 12.,40.,8.,40.
    p0,p1,p2 = x[0:2],x[2:4],x[4:6]; l2 = x[6]
    d1 = unit(p1-p0); r1,t2 = arc_end(p1,d1,p2); p3 = p2+l2*t2; r2,t4 = arc_end(p3,t2,p0)
    return np.array([40*cross(t4,d1), 40*d1[1], 40*cross(t2,d1),
        (p2[1]-p1[1])-W if signed else abs(p2[1]-p1[1])-W,
        (p1[0]-p0[0])+W-L, p0[0]-W/2-G, p0[1]-(H-p2[1])])
slot_meant = np.array([14,14, 42,14, 42,26, 28.])

def rrect(x, signed=True):
    w,h,r = 100.,60.,10.
    p0,p1 = x[0:2],x[2:4]; d = unit(p1-p0); p = p1; dirs=[d]; rs=[]
    k = 4
    for i in range(3):
        q = x[k:k+2]; ln = x[k+2]; k += 3
        rho,t = arc_end(p,d,q); rs.append(rho); d = t; dirs.append(d); p = q+ln*d
    rho,t = arc_end(p,d,p0); rs.append(rho)
    f = lambda v: v-r if signed else abs(v)-r
    return np.array([100*cross(t,dirs[0]), 100*dirs[0][1], 100*dirs[1][0], 100*dirs[2][1], 100*dirs[3][0],
        f(rs[0]),f(rs[1]),f(rs[2]),f(rs[3]),
        p1[0]-p0[0]+2*r-w, x[6]+2*r-h, p0[0]-r, p0[1]])
rrect_meant = np.array([10,0, 90,0, 100,10, 40., 90,60, 80., 0,50, 40.])

def jac(F,x,eps=1e-7):
    f0 = F(x); J = np.zeros((len(f0),len(x)))
    for i in range(len(x)):
        y = x.copy(); y[i]+=eps; J[:,i]=(F(y)-f0)/eps
    return J
def follow(F,x0,steps=400):
    f0 = F(x0); x = x0.copy()
    for s in range(1,steps+1):
        t = s/steps
        for it in range(20):
            g = F(x)-(1-t)*f0
            if not np.all(np.isfinite(g)): return None
            if np.linalg.norm(g) < 1e-10: break
            J = jac(lambda y: F(y),x)
            try: dx = np.linalg.solve(J,-g)
            except np.linalg.LinAlgError: return None
            if np.linalg.norm(dx) > 30: return None   # a wall: the step blows up
            x = x+dx
        else: return None
    return x
for name,F,meant,ext in (("slot",slot,slot_meant,40.),("rrect",rrect,rrect_meant,100.)):
    assert np.linalg.norm(F(meant))<1e-9 and np.linalg.norm(F(meant,False))<1e-9
    for signed in (True,False):
        for noise in (0.05,0.10,0.20):
            m=o=w=0
            for c in range(100):
                x0 = meant + rng.uniform(-1,1,len(meant))*noise*ext
                x = follow(lambda y: F(y,signed), x0)
                if x is None: w+=1
                elif np.linalg.norm(x-meant)<1e-5: m+=1
                else: o+=1
            print(f"{name:6s} signed={signed!s:5s} noise={noise:.2f}  meant/other/none = {m}/{o}/{w}")
