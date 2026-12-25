"""genc.py <seed> <n> <out> <h: plate|pocket|mix> : outlines of lines and arcs with only outward corners, and requests; truth by eroding and dilating slices of the outline."""
import random,sys,math
import numpy as np
from shapely.geometry import Polygon,Point
from shapely.ops import unary_union
R=random.Random(int(sys.argv[1])); n=int(sys.argv[2]); out=sys.argv[3]; kind=sys.argv[4]
GX,GW=np.polynomial.legendre.leggauss(40)
def poly(o,N=1200):
    p=[]
    for i,(x,y,q) in enumerate(o):
        X,Y,_=o[(i+1)%len(o)]
        if q==0: p.append((x,y)); continue
        th=4*math.atan(q); d=math.hypot(X-x,Y-y); r=d/2/math.sin(abs(th)/2); c=r*math.cos(abs(th)/2)*(1 if th>0 else -1)
        cx,cy=(x+X)/2-(Y-y)/d*c,(y+Y)/2+(X-x)/d*c; a=math.atan2(y-cy,x-cx)
        # vertices on the equal-area polygon's radius
        m=max(8,int(N*abs(th)/6.3)); st=th/m; rr=r*math.sqrt(abs(st)/math.sin(abs(st)))
        for k in range(m):
            rk=r if k==0 else rr
            p.append((cx+rk*math.cos(a+k*st),cy+rk*math.sin(a+k*st)))
    return Polygon(p)
def tang(o,i):
    x,y,q=o[i]; X,Y,_=o[(i+1)%len(o)]; a=math.atan2(Y-y,X-x); h=2*math.atan(q); return a-h,a+h
def turn(o,i): 
    d=(tang(o,i)[0]-tang(o,i-1)[1])%(2*math.pi); return d-2*math.pi if d>math.pi else d
def er(P,s): return P if s<=0 else P.buffer(-s,quad_segs=300)
def di(P,s): return P if s<=0 else P.buffer(s,quad_segs=300)
def side(o,i):
    x,y,q=o[i]; X,Y,_=o[(i+1)%len(o)]
    if q==0: L=math.hypot(X-x,Y-y); return ('l',(x,y),((X-x)/L,(Y-y)/L))
    th=4*math.atan(q); d=math.hypot(X-x,Y-y); R_=d/2/math.sin(abs(th)/2); c=R_*math.cos(abs(th)/2)*(1 if th>0 else -1)
    return ('c',((x+X)/2-(Y-y)/d*c,(y+Y)/2+(X-x)/d*c),R_,1 if th>0 else -1)
def meet(a,b,s,p):
    """the point s in from both sides, by Newton from p"""
    def f(sd,x,y):
        if sd[0]=='l': u=sd[2]; return (x-sd[1][0])*-u[1]+(y-sd[1][1])*u[0]-s,(-u[1],u[0])
        dx,dy=x-sd[1][0],y-sd[1][1]; d=math.hypot(dx,dy); return sd[3]*(sd[2]-d)-s,(-sd[3]*dx/d,-sd[3]*dy/d)
    x,y=p
    for _ in range(30):
        u,g=f(a,x,y); v,h=f(b,x,y); D=g[0]*h[1]-g[1]*h[0]; x-=(u*h[1]-v*g[1])/D; y-=(g[0]*v-h[0]*u)/D
    return (x,y),f(a,x,y)[1],f(b,x,y)[1]
def corner(o,i,s):
    p=o[i][:2]
    for k in range(1,17): (p,g,h)=meet(side(o,i-1),side(o,i),s*k/16,p)
    return p,g,h
def exact(o,s,r=None):
    """area and length of the outline s in, exactly"""
    k=len(o); c=[corner(o,i,s)[0] if s else o[i][:2] for i in range(k)]; A=L=0
    for i in range(k):
        p,q=c[i],c[(i+1)%k]; A+=(p[0]*q[1]-q[0]*p[1])/2; sd=side(o,i)
        if sd[0]=='l': L+=math.hypot(q[0]-p[0],q[1]-p[1]); continue
        rr=sd[2]-sd[3]*s; t=((math.atan2(q[1]-sd[1][1],q[0]-sd[1][0])-math.atan2(p[1]-sd[1][1],p[0]-sd[1][0]))*sd[3])%(2*math.pi)
        A+=sd[3]*rr*rr/2*(t-math.sin(t)); L+=rr*t
    return A,L
def cut(o,i,r,s,rho):
    """what rounding corner i by rho takes off the outline s in: the region between its two sides and the disc about the corner r in"""
    e,g,h=corner(o,i,r); m=corner(o,i,s)[0]
    # boundary: foot a on side i-1, along it to m, along side i to foot b, back by the disc
    def seg(sd,p,q):
        ch=(p[0]*q[1]-q[0]*p[1])/2
        if sd[0]=='l': return ch
        rr=sd[2]-sd[3]*s; t=((math.atan2(q[1]-sd[1][1],q[0]-sd[1][0])-math.atan2(p[1]-sd[1][1],p[0]-sd[1][0]))*sd[3])%(2*math.pi)
        if t>math.pi*1.5: t-=2*math.pi
        return ch+sd[3]*rr*rr/2*(t-math.sin(t))
    a=(e[0]-g[0]*rho,e[1]-g[1]*rho); b=(e[0]-h[0]*rho,e[1]-h[1]*rho)
    t=(math.atan2(h[1],h[0])-math.atan2(g[1],g[0]))%(2*math.pi)
    disc=(a[0]*b[1]-b[0]*a[1])/2+rho*rho/2*(t-math.sin(t))
    return seg(side(o,i-1),a,m)+seg(side(o,i),m,b)-disc
def section(o,P,r,s,rho,U): return exact(o,s)[0]-sum(cut(o,i,r,s,rho) for i in U)
def truth(o,r,h,ends,U):
    P=None; end=0
    for x,w in zip(GX,GW):   # depth r(1-cos t), offset r(1-sin t)
        t=(x+1)*math.pi/4; end+=w*math.pi/4*section(o,P,r,r*(1-math.sin(t)),r*math.sin(t),U)*r*math.sin(t)
    return ends*end+section(o,P,r,0,r,U)*(h-ends*r)
def limit(o):
    P=poly(o,200); lo,hi=0,20
    want=len(o)
    def ok(r):
        E=er(P,r)
        if E.is_empty or E.geom_type!='Polygon': return False
        # each side keeps a stretch: some point r in from its interior is exactly r deep
        for i in range(len(o)):
            x,y,q=o[i]; X,Y,_=o[(i+1)%len(o)]; f=False
            for k in range(1,60):
                u=k/60; 
                if q==0: px,py=x+(X-x)*u,y+(Y-y)*u; a=math.atan2(Y-y,X-x)
                else:
                    th=4*math.atan(q); d=math.hypot(X-x,Y-y); rr=d/2/math.sin(th/2); a0=tang(o,i)[0]; a=a0+th*u
                    px,py=x+rr*(math.sin(a)-math.sin(a0)),y-rr*(math.cos(a)-math.cos(a0))
                nx,ny=-math.sin(a),math.cos(a)
                if P.exterior.distance(Point(px+nx*r,py+ny*r))>r*(1-1e-4): f=True; break
            if not f: return False
        return True
    for _ in range(22):
        m=(lo+hi)/2; lo,hi=(m,hi) if ok(m) else (lo,m)
    return lo
def outline():
    while True:
        k=R.choice([2,2,3,3,4,5]); t=sorted(R.uniform(0,6.283) for _ in range(k)); 
        if min((t[(i+1)%k]-t[i])%6.2832 for i in range(k))<.35: continue
        o=[(round(R.uniform(.6,1.6)*math.cos(a),6),round(R.uniform(.6,1.6)*math.sin(a),6),0.0) for a in t]
        qs=[R.choice([0,round(R.uniform(.05,1.3),6),round(-R.uniform(.05,.5),6)]) for _ in o]
        o=[(x,y,q) for (x,y,_),q in zip(o,qs)]
        if not any(qs): continue
        P=poly(o,100)
        if not P.is_valid or P.area<.15 or not P.exterior.is_ccw: continue
        if any(turn(o,i)<.05 or turn(o,i)>3.05 for i in range(k)): continue
        return o
S=open(out+'.txt','w')
if __name__=='__main__':
    for j in range(n):
        o=outline(); L=limit(o); h=R.choice([.3,1,1,2]); m=kind if kind!='mix' else R.choice(['plate','plate','pocket'])
        ends=1 if m=='pocket' else R.choice([1,2]); lim=min(L,h/ends); r=float('%.6g'%(lim*R.choice([.05,.2,.4,.6,.8,.9,.95,1.05]))); share=r/lim
        U=set(range(len(o))) if R.random()<.55 else {i for i in range(len(o)) if R.random()<.5}
        want=('B' if m=='pocket' else 'T' if ends==1 else 'T B')+''.join(f' u{i}' for i in U)
        tr=truth(o,r,h,ends,U) if share<1 else 0
        if m=='pocket' and share<1: tr=18*18*(1+2*h)-tr
        pose=R.choice(['0','0','1,-2,0.5,3,-0.2,0.7','-1,0.3,2,-4,1,5'])
        S.write(f"c{sys.argv[1]}-{j}; {m}; {h}; {' '.join(f'{x},{y},{q}' for x,y,q in o)}; {r}; f; {want}; {R.randint(1,10**9)}; {pose}; {share:.3f}; {tr:.10f}; {' '.join('%.0f'%math.degrees(turn(o,i)) for i in range(len(o)))}\n")
