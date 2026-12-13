import sys
from mpmath import mp, mpf, cos, sin, atan2, sqrt, acos, pi, findroot
mp.dps = 60
def V(xs): return [mpf(x) for x in xs]
def dot(a,b): return sum(x*y for x,y in zip(a,b))
rows=[]
for line in open(sys.argv[1]):
    if not line.startswith("P3 "): continue
    t=line.split()
    held, psi = t[1], t[2]
    i=t.index("S"); S=V(t[i+1:i+4])
    i=t.index("U"); U=V(t[i+1:i+4])
    i=t.index("V"); Vv=V(t[i+1:i+4])
    i=t.index("AB"); a,b=V(t[i+1:i+3])
    i=t.index("O"); O=V(t[i+1:i+4])
    i=t.index("M"); M=V(t[i+1:i+4])
    i=t.index("NEW"); new=V(t[i+1:i+4])
    i=t.index("OLD"); old=V(t[i+1:i+4])
    # true height: h + p*k(theta) + q*s(theta)
    p = a*dot(U,M); q=b*dot(Vv,M)
    d=[s-o for s,o in zip(S,O)]
    if held=="arc":
        c0 = dot(d,M) - p   # centre-form constant: anchor at theta=0 => centre = S - a U
    else:
        c0 = dot(d,M)
    A = sqrt(p*p+q*q); phi=atan2(q,p)
    x = -c0/A
    if abs(x)>1:
        print(held,psi,"a=",float(a),"NO CROSSING true; x-1=",float(abs(x)-1)); 
        root = mpf(0) if x>1 else pi
    else:
        root = acos(x)
    tf, tr = phi+root, phi-root
    def wrap(z):
        z = (z+pi) % (2*pi) - pi
        return z
    en = max(abs(wrap(new[1]-tf)), abs(wrap(new[2]-tr)))
    eo = max(abs(wrap(old[1]-tf)), abs(wrap(old[2]-tr)))
    print(f"{held:7} psi={psi:6} a={float(a):8.1f} true_psi={float(root):.3e} err_new={float(en):.2e} err_old={float(eo):.2e} rel_new={float(en/root) if root else 0:.1e} rel_old={float(eo/root) if root else 0:.1e} crest_err_new={float(abs(wrap(new[0]-phi))):.1e} metres_new={float(en*root*A):.1e} metres_old={float(eo*root*A):.1e}")
