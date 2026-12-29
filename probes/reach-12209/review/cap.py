import numpy as np
from math import *
def shared(R,L,r,z0,z1,tilt,off,n=6000,m=3000):
    # rod R about z |z|<L ; rod r axis tilted about y, at y=off
    s,c=sin(tilt),cos(tilt); u=z0+(z1-z0)*(np.arange(n)+.5)/n; tot=0.
    for th in np.array_split(pi*(np.arange(m)+.5)/m,30):
        U,T=np.meshgrid(u,th); w=r*np.cos(T); x=U*s+w*c; z=U*c-w*s
        h=np.sqrt(np.maximum(R*R-x*x,0)); hh=r*np.sin(T)
        l=np.where(abs(z)<L,np.maximum(np.minimum(h,off+hh)-np.maximum(-h,off-hh),0),0)*hh
        tot+=l.sum()
    return tot*(z1-z0)/n*pi/m
V=lambda R,L:pi*R*R*L
for name,R,r,z1,tilt,off,t in [("1:15",.01,0.009999295677080633,0.04200926212514753,1.5392326423246632,0,None),("1:22",.01,0.009979865716528294,0.06290556963773172,0.5102996698057627,1.3264407626691518e-6,None),("2:1",.01,0.009999715783454759,0.04833104207187806,0.862619415963676,0,None)]:
    t={"1:15":0.0027753,"1:22":0.001269,"2:1":0.000886}[name]
    def un(z0): 
        a,b=R-t,r-t
        return V(a,.16-2*t)+V(b,z1-t-z0)-shared(a,.08-t,b,z0,z1-t,tilt,off)
    print(name,"cap moved vs cap unmoved, relative",(un(0)-un(t))/un(0))
