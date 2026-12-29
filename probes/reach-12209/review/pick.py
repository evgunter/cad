import numpy as np, sys
from math import *
M=(1<<64)-1
class G:
    def __init__(s,x): s.x=x&M
    def n(s):
        s.x=(s.x+0x9E3779B97F4A7C15)&M; z=s.x
        z=((z^(z>>30))*0xBF58476D1CE4E5B9)&M; z=((z^(z>>27))*0x94D049BB133111EB)&M
        return ((z^(z>>31))>>11)/2**53
    def of(s,a,b): return a+(b-a)*s.n()
    def log(s,a,b): return exp(s.of(log(a),log(b)))
seed=int(sys.argv[1]); R=.01; th=np.linspace(0,2*pi,721); hits=[]; near=0
for i in range(int(sys.argv[2])):
    g=G(seed*1000003+i*7919); [g.n() for _ in range(3)]; [g.n() for _ in range(4)]
    tilt=radians(g.of(25,90)); r=g.log(.0005,.007); off=g.of(-1,1)*(R-r)*.98
    half=sqrt(R*R-off*off)/sin(tilt); t=g.log(.0003,.004); z0=-half+g.of(0,2*half); tap=int(g.n()*3)==0
    if tap or t>=.45*R: continue
    s,c=sin(tilt),cos(tilt)
    def far(R,r):
        y=off+r*np.cos(th); w=r*np.sin(th); ok=abs(y)<R
        return max((-np.sqrt(np.maximum(R*R-y*y,0))-w*c)[ok]/s) if ok.any() else -9
    if z0>far(R,r) and z0-t<far(R-t,r+t): 
        side=abs(off)+r+t<R-t
        near+=side
        if side: hits.append(i)
print(len(hits),*hits)
