import mpmath as mp
mp.mp.dps=60; m=mp.mpf
for sl,s2 in((1e-6,0),):
    y0=m(599.999999); hx,hy=m(0.9999999999995),m(9.999999999995e-7)
    n=mp.sqrt(m(1)+m(1e-6)**2); HX,HY=1/n,m(1e-6)/n
    ux,uy=(m(1),m(6.123233995736766e-17)); vx,vy=(m(-6.123233995736766e-17),m(1)); oy=m(-1.1368683772161603e-13)
    py=oy+vy*y0; px=vx*y0; dx=ux*hx+vx*hy; dy=uy*hx+vy*hy
    a=(600-py)/dy
    print('exact from stored frame, along',mp.nstr(a,20),'built 1.0000001111013717 diff eps',mp.nstr((m(1.0000001111013717)-a)*1e9,8))
    a2=(600-y0)/hy; print('frame exact identity, along',mp.nstr(a2,20),'off typed x',mp.nstr((a2*hx-(m(600.)-y0)/m(1e-6))*1e9,5), 'x', mp.nstr((600-y0)/m(1e-6),20))
