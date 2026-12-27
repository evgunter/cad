import sys; sys.path.insert(0,'/tmp/claude-0/s/931986972901/scratchpad/n4')
from orc import *
from math import *
# tilt so the rim gate reads 0.9 eps; how far the circle stands off the plane, and off the true section curve
eps=1e-9
for a,c,f in [(100,1,.999),(100,1,.9),(100,1,.3),(1,100,.9),(1,1.5,.9),(1,1,.9)]:
    h0=c; z=f*c; k=sqrt(1-f*f); rho=a*k; t=.9*eps/rho
    n=[sin(t),0,cos(t)]; p=[0,0,z]
    r='S '+fr([a,c,0,0,0,0,0,1,1,0,0]+p+n+[0,1,0])
    o=run('/tmp/claude-0/s/931986972901/scratchpad/n4/gb','review_n4_probe::n4_io',[r],eps,'par')[0].split()
    # true section at phi=0: rho' with z' = z - tan t * rho'
    import mpmath as mp; mp.mp.dps=40
    g=lambda x: (x/a)**2+((z-mp.tan(t)*x)/c)**2-1
    x=mp.findroot(g,rho); dz=mp.tan(t)*x
    print(a,c,f,o[6],'rim off plane/eps %.3g'%(rho*sin(t)/eps),'true point to circle/eps %.4g'%float(mp.sqrt((x-rho)**2+dz**2)/eps), 'radius given-true/eps %.4g'%((float(o[-2] if len(o)<26 else o[25])-rho)/eps if False else 0))
