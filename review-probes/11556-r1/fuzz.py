import random, sys, time, collections
import numpy as np, shapely
from shapely.geometry import Polygon, LineString, box, Point
from shapely import affinity
from shapely.ops import unary_union
from lib import *
def poly(pts):
    out=[];n=len(pts)
    for i,(x,y,b) in enumerate(pts):
        x1,y1,_=pts[(i+1)%n]; out.append((x,y))
        if b:
            dx,dy=x1-x,y1-y; c=math.hypot(dx,dy); th=4*math.atan(b); r=c/(2*math.sin(th/2))
            mx,my=(x+x1)/2,(y+y1)/2; h=r*math.cos(th/2)
            cx,cy=mx-dy/c*h,my+dx/c*h
            a0=math.atan2(y-cy,x-cx); k=max(8,int(abs(th)/.004))
            for j in range(1,k): out.append((cx+abs(r)*math.cos(a0+th*j/k),cy+abs(r)*math.sin(a0+th*j/k)))
    return Polygon(out)
class V:
    def __init__(s,loops,h,slide=(0,0)): s.loops=loops;s.h=h;s.slide=slide;s.p=poly(loops[0])
    def __init_holes__(s):pass
    def levels(s): return [0,s.h]
    def sec(s,z):
        if not 0<z<s.h: return Polygon()
        p=poly(s.loops[0])
        for q in s.loops[1:]: p=p.difference(poly(q))
        return affinity.translate(p,s.slide[0]*z/s.h,s.slide[1]*z/s.h)
    def node(s,doc):
        n=prof(doc,*[loop(l) for l in s.loops])
        if s.slide==(0,0): return doc.insert(Node.extrude(n,L(s.h*m))),ID
        return doc.insert(Node.extrude(n,L(s.h*m),(L(s.slide[0]*m),L(s.slide[1]*m)))),ID
    def __repr__(s): return f'V({s.loops},{s.h},{s.slide})'
class Hx:
    def __init__(s,pts,w): s.pts=pts;s.w=w;s.p=poly(pts)
    def levels(s): return sorted({p[1] for p in s.pts})
    def sec(s,z):
        x0,_,x1,_=s.p.bounds
        g=s.p.intersection(LineString([(x0-1,z),(x1+1,z)]))
        r=[box(q.bounds[0],-s.w,q.bounds[2],0) for q in getattr(g,'geoms',[g]) if q.length>0]
        return unary_union(r) if r else Polygon()
    def node(s,doc): return ext(doc,s.w,loop(s.pts)), UP
    def __repr__(s): return f'Hx({s.pts},{s.w})'
class R:
    def __init__(s,pts): s.pts=pts;s.p=poly(pts)
    def levels(s): return sorted({p[1] for p in s.pts})
    def sec(s,z):
        x0,_,x1,_=s.p.bounds
        g=s.p.intersection(LineString([(-1,z),(x1+1,z)]))
        r=[]
        for q in getattr(g,'geoms',[g]):
            if q.length>0:
                a,_,b,_=q.bounds
                d=Point(0,0).buffer(b,quad_segs=400)
                if a>1e-9: d=d.difference(Point(0,0).buffer(a,quad_segs=400))
                r.append(d)
        return unary_union(r) if r else Polygon()
    def node(s,doc): return rev(doc,loop(s.pts)), UP
    def __repr__(s): return f'R({s.pts})'
rnd=random.Random()
B=[0,0,0,.4,-.4,1,-1,.2,-.2]
def simple(pts):
    p=poly(pts)
    return p.is_valid and p.area>.05 and p.exterior.is_ccw
def outline(cx=0):
    while 1:
        k=rnd.choice(['rect','disc','Lsh','poly','round'])
        g=lambda a,b: rnd.randint(int(a*4),int(b*4))/4
        if k=='rect':
            w,h=g(.5,3),g(.5,2); x,y=g(-1.5,.5),g(-1,.5)
            p=[(x,y,rnd.choice(B)),(x+w,y,rnd.choice(B)),(x+w,y+h,rnd.choice(B)),(x,y+h,rnd.choice(B))]
        elif k=='disc':
            r=g(.25,1.25);x,y=g(-1,1),g(-.5,.5); p=[(x+r,y,1),(x-r,y,1)]
        elif k=='Lsh':
            p=[(-1,-1),(1.5,-1),(1.5,-.5),(0,-.5),(0,1),(1.5,1),(1.5,1.5),(-1,1.5)]
            p=[(a,b,rnd.choice([0,0,0,0,.2,-.2,.4])) for a,b in p]
        elif k=='round':
            w,h=g(1,3),g(1,2);x,y=g(-1.5,0),g(-1,0);r=rnd.choice([.25,.5]);t=math.tan(math.pi/8)
            if 2*r>=w or 2*r>=h: continue
            p=[(x+r,y,0),(x+w-r,y,t),(x+w,y+r,0),(x+w,y+h-r,t),(x+w-r,y+h,0),(x+r,y+h,t),(x,y+h-r,0),(x,y+r,t)]
        else:
            n=rnd.randint(3,6);a=sorted(rnd.sample(range(16),n))
            p=[(rnd.choice([.5,1,1.5])*math.cos(q*math.pi/8),rnd.choice([.5,1,1.5])*math.sin(q*math.pi/8),rnd.choice(B)) for q in a]
        if simple(p): return p
def rprof():
    while 1:
        # r-z polyline: axis up. right-hand boundary from bottom to top
        lv=[0,.5,1,1.5][:rnd.randint(2,4)]
        rs=[rnd.choice([.25,.5,.75,1,1.25]) for _ in range(rnd.randint(2,4))]
        pts=[(0,0,0)]; z=0
        pts.append((rs[0],0,rnd.choice([0,0,.4142135623730951,-.4142135623730951,.2,-.2])))
        for r in rs[1:]:
            if rnd.random()<.5: z+=.5
            if (r,z)==pts[-1][:2]: z+=.5
            pts.append((r,z,rnd.choice([0,0,0,.4142135623730951,-.4142135623730951,.2,-.2])))
        pts[-1]=pts[-1][:2]+(0,)
        if z==0: continue
        pts.append((0,z,0))
        if simple(pts) and poly(pts).bounds[0]>-1e-12: return pts
def hprof():
    while 1:
        k=rnd.choice(['cyl','slab','poly'])
        if k=='cyl': pts=[(-.75,0,rnd.choice([0,0,.2])),(.75,0,rnd.choice(B)),(.75,.5,rnd.choice(B)),(-.75,.5,rnd.choice(B))]
        elif k=='slab':
            pts=[(-1.5,0,0),(1.5,0,0),(1.5,.5,rnd.choice(B)),(.5,.5,0),(.5,1,rnd.choice(B)),(-.5,1,0),(-.5,.5,0),(-1.5,.5,0)]
        else:
            pts=[(-1,0,0),(-.25,0,rnd.choice(B)),(.25,.5,rnd.choice(B)),(1,.5,0),(1,1,rnd.choice(B)),(-1,1,rnd.choice(B))]
        if simple(pts): return pts
def part():
    k=rnd.choice('VVHRRR')
    if k=='V':
        ls=[outline()]
        if rnd.random()<.35:
            r=rnd.choice([.25,.5]);c=poly(ls[0]).representative_point();x,y=round(c.x*4)/4,round(c.y*4)/4
            h=[(x+r,y,1),(x-r,y,1)]
            if poly(ls[0]).buffer(-.05).contains(poly(h)): ls.append(h)
        return V(ls,rnd.choice([.5,1]),rnd.choice([(0,0)]*3+[(.5,0),(.25,-.5)]))
    if k=='H': return Hx(hprof(),rnd.choice([.5,1,2]))
    return R(rprof())
def scene():
    a,b=part(),part()
    la,lb=rnd.choice(a.levels()),rnd.choice(b.levels())
    global HAIR
    HAIR=rnd.choice([0]*8+[.01,-.01,30*EPS,-30*EPS,.4*EPS,-.4*EPS])
    dz=la-lb+HAIR
    dx,dy=rnd.randint(-6,6)/4,rnd.randint(-6,6)/4
    ang=rnd.choice([0,0,math.pi/2,rnd.random()*6])
    if rnd.random()<.2: dx+=rnd.random()/10
    return a,b,(dx,dy,dz),ang
def place(p,mv,ang): return affinity.translate(affinity.rotate(p,ang,origin=(0,0),use_radians=True),mv[0],mv[1])
def oracle(a,b,mv,ang):
    lv=sorted(set(a.levels())|{z+mv[2] for z in b.levels()})
    lv=[z for i,z in enumerate(lv) if i==0 or z-lv[i-1]>1e-6]
    zs=[]
    for z0,z1 in zip(lv,lv[1:]):
        if z1-z0>5e-3: zs+=list(np.linspace(z0+2e-3,z1-2e-3,14))
    for z in zs:
        i=a.sec(z).intersection(place(b.sec(z-mv[2]),mv,ang))
        if i.buffer(-3e-3).area>1e-7: return 'overlap',z
    # touches at levels
    n=0; ar=0
    for z in lv:
        d=1e-7
        A0,A1=a.sec(z-d),a.sec(z+d); B0,B1=[place(b.sec(z-mv[2]+s*d),mv,ang) for s in (-1,1)]
        t=[]; real=[]
        for x,y in ((A0,B1),(A1,B0)):
            if x.is_empty or y.is_empty: continue
            real.append(x.intersection(y).buffer(-1e-5))
            t.append(x.buffer(1.2e-3).intersection(y.buffer(1.2e-3)))
        if t:
            g=unary_union(t)
            rr=unary_union(real); comps=[q for q in getattr(g,'geoms',[g]) if q.area>0]
            ar+=not rr.is_empty
            n+=(not rr.is_empty)+len([q for q in comps if not q.intersects(rr)])
    return 'apart',n
if __name__=='__main__':
    seed,secs=int(sys.argv[1]),float(sys.argv[2]); t0=time.time(); c=collections.Counter(); i=0
    quiet_only=os.environ.get('R1_FAULT','')
    while time.time()-t0<secs:
        i+=1; rnd.seed(seed*1000003+i)
        a,b,mv,ang=scene(); turned=rnd.random()<.5
        def build(doc):
            na,fa=a.node(doc); nb,fb=b.node(doc)
            return [(na,fa),(nb,fmul(turnframe((0,0,1),ang,mv),fb))]
        try: s,x,n=check(build,turned)
        except Exception as e: s,x,n='EXC',[repr(e)[:200]],0
        if s in('REFUSED','EXC'):
            c[s]+=1; c[x[0][:60]]+=1; continue
        o=oracle(a,b,mv,ang)
        c[s,o[0]]+=1
        if s=='QUIET' and o[0]=='apart' and abs(HAIR)==30*EPS:
            o2=oracle(a,b,(mv[0],mv[1],mv[2]+math.copysign(.01,HAIR)),ang)
            if o2[0]=='overlap': print('!!HAIR',seed,i,turned,a,b,mv,ang,flush=True)
            continue
        if turned and s=='x': pass
        if s=='QUIET' and (o[0]=='overlap' and True): print('!!SILENT',seed,i,turned,a,b,mv,ang,o,flush=True)
        if s=='QUIET' and o[0]=='apart':
            c['seats',n>0]+=1
            if (n or 0)<o[1]: print('??TOUCH',seed,i,turned,a,b,mv,ang,o,n,flush=True)
        if s=='OVERLAP' and o[0]=='apart' and abs(mv[2]*4-round(mv[2]*4))<1e-12: c['overlap-but-apart']+=1; print('~~OVER',seed,i,o,flush=True)
        if s=='LOUD' and o[0]=='apart':
            for l in x:
                import re; pass
    print(seed,i,'scenes'); [print('  ',v,k) for k,v in c.most_common(25)]
