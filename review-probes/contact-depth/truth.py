import cmath,math
def least(f,n=4000):
    k=min(range(n+1),key=lambda i:f(i/n)); a,b=max(0,(k-1)/n),min(1,(k+1)/n)
    for _ in range(200):
        p,q=a+(b-a)/3,b-(b-a)/3
        if f(p)<f(q): b=q
        else: a=p
    return (a+b)/2,f((a+b)/2)
def horn(k,want):
    be=2*math.atan(k);t=1.2;ph=be+.5
    S=lambda r:((1+0j,cmath.exp(1j*ph)),(r*cmath.exp(1j*t),cmath.exp(1j*(t+ph))))
    op=lambda r:least(lambda v:cmath.phase(((1-v)*S(r)[0][1]+v*S(r)[1][1])/((1-v)*S(r)[0][0]+v*S(r)[1][0]))-be)
    lo,hi=1.,60.
    for _ in range(100):
        m=(lo+hi)/2
        if op(m)[1]>want: lo=m
        else: hi=m
    return S(lo),op(lo)
eps=1e-9
print("k     g(eps)  opening     sampled depth of the arc past the line, eps   |C| |L| at the least")
for k in (0.0,.05,.2,.6):
    for g in (30,3,0,-.5,-1.5,-3,-30,-1e4):
        if k==0: a=g*eps
        else:
            r=1/(2*math.sin(2*math.atan(k))); a=math.copysign(math.sqrt(2*abs(g)*eps/r),g) if g else 0.
        s,(v,o)=horn(k,a)
        L=(1-v)*s[0][0]+v*s[1][0]; C=(1-v)*s[0][1]+v*s[1][1]
        u=L/abs(L)
        # arc from the origin along chord C, tangent at the origin turned -beta from the chord
        be=2*math.atan(k); worst=0;far=0
        for i in range(1,200001):
            x=(i/200000)**2*abs(L)
            if k==0:
                p=C/abs(C)*min(x,abs(C))
            else:
                R=abs(C)/(2*math.sin(be)); th=min(x/R,2*be)
                p=(C/abs(C))*cmath.exp(-1j*be)*R*complex(math.sin(th),1-math.cos(th))
            q=p/u
            if 0<=q.real<=abs(L): worst=min(worst,q.imag)
        print(f"{k:<5} {g:<8} {o:+.3e}  {worst/eps:+.4g}   {abs(C):.3f} {abs(L):.3f}")
