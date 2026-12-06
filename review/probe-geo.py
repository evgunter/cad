import numpy as np

def brentq(f,a,b):
    fa=f(a)
    for _ in range(200):
        m=(a+b)/2; fm=f(m)
        if (fm<0)==(fa<0): a,fa=m,fm
        else: b=m
    return (a+b)/2

# Y: circular cylinder, axis dhat, radius R, cut by z=0 -> ellipse; vertex at its y-min point at origin.
d = np.array([1.0, 0.001, -1.0]); dh = d/np.linalg.norm(d)
def frame(dh):
    e1 = np.cross(dh,[0,0,1.0]); e1/=np.linalg.norm(e1); e2=np.cross(dh,e1); return e1,e2
e1,e2 = frame(dh)
def ellipse(R, P0):
    # point(u) on z=0: P0 + R(cos u e1 + sin u e2) + v d, v = -(P0z + R(...)z)/dz
    a = R*(e1 - e1[2]/dh[2]*dh); b = R*(e2 - e2[2]/dh[2]*dh); c = P0 - P0[2]/dh[2]*dh
    return c,a,b
def setup(R):
    c,a,b = ellipse(R, np.zeros(3))
    # y(u) = c_y + a_y cos u + b_y sin u; min at u* : -a_y sin + b_y cos = 0
    us = np.arctan2(b[1], a[1]) + np.pi  # minimum
    p = c + a*np.cos(us) + b*np.sin(us)
    c = c - p
    t1 = -a*np.sin(us)+b*np.cos(us); t2 = -a*np.cos(us)-b*np.sin(us)
    k = np.linalg.norm(np.cross(t1,t2))/np.linalg.norm(t1)**3
    return c,a,b,us,k,t1
for R in [0.25,0.3]:
    print(R, setup(R)[4], setup(R)[5])
R = brentq(lambda R: setup(R)[4]-2.0, 0.05, 2)
c,a,b,us,k,t1 = setup(R)
print("R",R,"kappa",k,"tangent",t1/np.linalg.norm(t1),"u*",us)
print("c",c,"a",a,"b",b)
# X: circle radius 1 center (0,1,0) swept along -z. Y: ellipse E(u)+h dh, h>=0.
# find intersection: for given u,h, point Py; X: x^2+(y-1)^2=1, z<=0
def F(u,h):
    P = c + a*np.cos(u)+b*np.sin(u) + h*dh
    return P[0]**2+(P[1]-1)**2-1, P
# scan
best=None
for h in np.linspace(1e-4,0.03,300):
    us_ = np.linspace(us-0.1, us+0.1, 4001)
    vals = [F(u,h)[0] for u in us_]
    for i in range(len(vals)-1):
        if vals[i]*vals[i+1] < 0:
            u0 = brentq(lambda u: F(u,h)[0], us_[i], us_[i+1])
            P = F(u0,h)[1]
            if best is None: best=(h,u0,P); print("meet h",h,"u-u*",u0-us,"P",P, "X angle phi", np.arcsin(P[0]))
            break
