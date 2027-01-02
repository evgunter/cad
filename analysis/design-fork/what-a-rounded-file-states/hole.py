import numpy as np
A=np.array([0,3.,0]);ax=np.array([0,-1.,0]);ta=np.tan(0.32175055)
c=np.array([-3.5103302,2.5,1.9177022]);d=np.array([-0.87758256,6.123234E-17,0.47942554]);d/=np.linalg.norm(d)
def cone(p):
    h=(p-A)@ax; r=np.linalg.norm((p-A)-h*ax); return (r-h*ta)*np.cos(0.32175055)
def cyl(p):
    w=p-c; return np.linalg.norm(w-(w@d)*d)-.05
def G(f,p,h=1e-6): return np.array([(f(p+h*e)-f(p-h*e))/(2*h) for e in np.eye(3)])
def foot(p):
    for _ in range(20):
        J=np.array([G(cone,p),G(cyl,p)]); p=p-np.linalg.lstsq(J,np.array([cone(p),cyl(p)]),rcond=None)[0]
    return p
def on(p,cone=cone):
    for _ in range(20): p=p-d*cone(p)/(G(cone,p)@d)
    return p
v7=np.array([0.13163738,2.55,-0.071913831]);v707=np.array([-0.13163738,2.55,0.071913831])
print('print residuals',cone(v7),cyl(v7),cone(v707),cyl(v707))
f7=foot(v7);f707=foot(v707);b707=on(v707-((v707-f7)-((v707-f7)@d)*d))
print('foot moves',np.linalg.norm(f7-v7),np.linalg.norm(f707-v707))
print('built #707 by generator through #7 vs loop cut at printed foot:',np.linalg.norm(b707-f707), cone(b707),cyl(b707))
g=np.cross(G(cone,f7),G(cyl,f7));print('sin angle',np.linalg.norm(g))
