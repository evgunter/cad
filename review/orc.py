import mpmath as mp
mp.mp.dps=50
f=mp.mpf
def truth(a,c,r,z):
    # distance from (r,z), r>=0,z>=0 to ellipse; robust via Eberly bisection
    a,c,r,z=map(f,(a,c,r,z)); r=abs(r); z=abs(z)
    if a<c: a,c,r,z=c,a,z,r
    if z<f(10)**-40: z=f(0)
    if r<f(10)**-40: r=f(0)
    # now a>=c, r along major a
    if z>0:
        if r>0:
            if a==c: return abs(mp.sqrt(r*r+z*z)-a)
            # t in (-c^2+c z, ...) : (a r/(t+a2))^2+(c z/(t+c2))^2=1
            lo=-c*c+c*z; hi=-c*c+mp.sqrt(a*a*r*r+c*c*z*z)
            g=lambda t:(a*r/(t+a*a))**2+(c*z/(t+c*c))**2-1
            for _ in range(400):
                m=(lo+hi)/2
                if m==lo or m==hi: break
                if g(m)>0: lo=m
                else: hi=m
                if hi-lo < mp.mpf(10)**-45*(abs(hi)+c*c): break
            t=(lo+hi)/2
            x=a*a*r/(t+a*a); y=c*c*z/(t+c*c)
            return mp.sqrt((x-r)**2+(y-z)**2)
        return abs(z-c)
    if a==c: return abs(r-a)
    if r<(a*a-c*c)/a:
        x=a*a*r/(a*a-c*c); y=c*mp.sqrt(1-(x/a)**2)
        return mp.sqrt((x-r)**2+y*y)
    return abs(r-a)
def bound(a,c,r,z):
    a,c,r,z=map(f,(a,c,r,z)); m,M=min(a,c),max(a,c)
    A=(r/a)**2; L=(z/c)**2; short=1-A-L; s=mp.sqrt(A+L); inw=short/(1+s); deep=max(inw,0)
    slope=mp.sqrt(A/a**2+L/c**2)+deep/m
    R=m*m/M; reach=r*r+z*z+M*M*max(short,0)
    return max(-inw/slope, inw*m, inw*(s/slope-deep*reach/(2*R)))
