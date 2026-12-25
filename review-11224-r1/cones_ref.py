# V(A∩B) by slices, no shared code: A x²+z²≤(1-y/2)², 0≤y≤2; B (y-.8)²+z²≤((x-.3)/2)², .3≤x≤2.3
import numpy as np
X,W=np.polynomial.legendre.leggauss(40)
def seg(f,a,b):
    if b<=a: return 0.
    m,h=(a+b)/2,(b-a)/2; th=np.pi/2*X  # y=m+h sin th, smooth at sqrt ends
    return float(np.sum(W*np.pi/2*np.cos(th)*h*f(m+h*np.sin(th))))
def inner(x):
    ra=lambda y:(1-y/2)**2-x*x; k=(x-.3)/2; rb=lambda y:k*k-(y-.8)**2
    lo,hi=max(0.,.8-k),min(2-2*abs(x),.8+k)
    if hi<=lo: return 0.
    c=[lo,hi]; r=np.roots([1.25,-2.6,1-x*x-k*k+.64])   # ra-rb
    c+= [float(t.real) for t in r if abs(t.imag)<1e-14 and lo<t.real<hi]; c.sort()
    f=lambda y:2*np.sqrt(np.maximum(0,np.minimum(ra(y),rb(y))))
    return sum(seg(f,a,b) for a,b in zip(c,c[1:]))
# breaks in x: ends, and where roots meet range ends / coincide
g=np.linspace(.3,.7,400001); 
D=lambda x:2.6**2-5*(1-x*x-((x-.3)/2)**2+.64)
br={.3,.54,.7}
from math import sqrt
for r in np.roots([5*1.25,-5*.15,5*.0225+6.76-8.2]): 
    if abs(r.imag)<1e-14 and .3<r.real<.7: br.add(float(r.real))
br=sorted(br); print('breaks',br)
for n in (4,16,64):
    v=0.
    for a,b in zip(br,br[1:]):
        e=np.linspace(0,1,n+1)
        for p,q in zip(e,e[1:]):
            # t->x with x=a+(b-a)*(1-cos(pi t))/2
            t=(p+q)/2+(q-p)/2*X; xs=a+(b-a)*(1-np.cos(np.pi*t))/2
            v+=np.sum(W*(q-p)/2*(b-a)*np.pi/2*np.sin(np.pi*t)*np.array([inner(x) for x in xs]))
    print(n,'%.17e'%v)
