import sys; sys.argv=['x']; exec(open('gen.py').read().split("if __name__")[0])
def surf(s,cols,U,V,ku,kv,du,dv): 
    return s.a("(BOUNDED_SURFACE()B_SPLINE_SURFACE(%d,%d,(%s),.UNSPECIFIED.,.F.,.F.,.F.)B_SPLINE_SURFACE_WITH_KNOTS((%s),(%s),(%s),(%s),.UNSPECIFIED.)GEOMETRIC_REPRESENTATION_ITEM()RATIONAL_B_SPLINE_SURFACE((%s))REPRESENTATION_ITEM('')SURFACE())"%(du,dv,','.join('('+','.join(s.p(*p) for p,_ in r)+')' for r in cols),ku[0],kv[0],ku[1],kv[1],','.join('('+','.join(repr(w) for _,w in r)+')' for r in cols)))
def zone(name,kind,a0,sw,way):
    """solid of revolution z0..z1; wall ball |z|<=.. or cone; closed rims + seam"""
    s=S(); q=max(1,math.ceil(sw/(math.pi/2)-1e-9)); A=arc(a0,sw,q)
    if kind=='ball': lo,hi=-.6,.4; M=arc(math.asin(lo)-.1,math.asin(hi)-math.asin(lo)+.2,2); G=[((x,y),w) for (x,y),w in M]; kv=kn(2);dv=2; r0,r1=math.cos(math.asin(lo)),math.cos(math.asin(hi))
    else: lo,hi=0.,1.; G=[((1.1,-.2),1.),((.4,1.2),1.)]; kv=('2,2','0.,1.');dv=1; r0,r1=1.,.5
    net=[[((x*g[0],y*g[0],g[1]),w*wg) for g,wg in G] for (x,y),w in A]
    if way: net=[list(r) for r in zip(*net)]
    W=surf(s,net,None,None,*((kn(q),kv,2,dv) if not way else (kv,kn(q),dv,2)))
    pts=[(r0,0,lo),(r1,0,hi)];a=[s.v(p) for p in pts]
    if kind=='ball': c=s.a("CIRCLE('',%s,1.)"%s.ax((0,0,0),(0,-1,0),(1,0,0)))
    else: c=line(s,*pts)
    va=edge(s,a[0],a[1],c)
    r=[edge(s,a[i],a[i],s.a("CIRCLE('',%s,%r)"%(s.ax((0,0,[lo,hi][i]),(0,0,1),(1,0,0)),[r0,r1][i]))) for i in(0,1)]
    pl=lambda o,n: s.a("PLANE('',%s)"%s.ax(o,n,(1,0,0)))
    F=[face(s,[(r[0],0)],pl((0,0,lo),(0,0,-1))),face(s,[(r[1],1)],pl((0,0,hi),(0,0,1))),face(s,[(r[0],1),(va,1),(r[1],0),(va,0)],W,not way)]
    finish(s,F,name)
import os
for f in os.listdir('gen'):
    if f.startswith('z_'): os.remove('gen/'+f)
for k in('ball','cone'):
    for sw in(T,T+.9e-9,T+3e-9,2.5*math.pi,3*math.pi,4*math.pi):
        for a0 in(0,2.3):
            for w in(0,1): zone('z_%s_%g_%g_%d'%(k,sw+ (1e3 if sw==T+3e-9 else 2e3 if sw==T+.9e-9 else 0),a0,w),k,a0,sw,w)
v=math.pi*((.4-.4**3/3)-(-.6+.6**3/3)); print('ball',v,'cone',math.pi/3*(1+.5+.25))
