"""Families of openings: spec lines for r3_spec on stdout, plane-geometry references to argv[3]."""
import sys,json,random,math
from shapely.geometry import Point,Polygon,box
from shapely.ops import unary_union
fam,seed,n=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]); refs={}
R=random.Random(seed*1000+7)
r=lambda a,b:round(R.uniform(a,b),2)
def disc(x,y,q): return Point(x,y).buffer(q*math.sqrt(1+0),quad_segs=2048) if q>0 else Polygon()
class S2:  # a 2-D shape that knows its text and its offset
    def __init__(s,kind,*a): s.k,s.a=kind,a
    def geo(s,d=0):
        a=s.a
        if s.k=='c': return disc(a[0],a[1],a[2]+d)
        if s.k=='b':
            return box(a[0]-d,a[2]-d,a[1]+d,a[3]+d) if a[1]-a[0]+2*d>0 and a[3]-a[2]+2*d>0 else Polygon()
        x,y,w,h,ang=a; w+=d;h+=d
        if w<=0 or h<=0: return Polygon()
        c,q=math.cos(ang),math.sin(ang)
        return Polygon([(x+u*w*c-v*h*q,y+u*w*q+v*h*c) for u,v in((-1,-1),(1,-1),(1,1),(-1,1))])
    def txt(s,sign,z0,z1,d=0):
        a=s.a
        if s.k=='c': return f"{sign}cylz {a[0]} {a[1]} 0 {a[2]+d:.6f} {z0:.6f} {z1:.6f} {s.spin}"
        if s.k=='b': return f"{sign}box {a[0]-d:.6f} {a[1]+d:.6f} {a[2]-d:.6f} {a[3]+d:.6f} {z0:.6f} {z1:.6f}"
        g=list(s.geo(d).exterior.coords)[:4]
        return f"{sign}prism {z0:.6f} {z1:.6f} "+" ".join(f"{x:.8f},{y:.8f}" for x,y in g)
def rnd(x,y,lo,hi):
    k=R.choice('ccbt')
    if k=='c': s=S2('c',x,y,r(lo,hi))
    elif k=='b':
        w,h=r(lo,hi),r(lo,hi); s=S2('b',round(x-w,2),round(x+w,2),round(y-h,2),round(y+h,2))
    else: s=S2('t',x,y,r(lo,hi),r(lo,hi),R.uniform(0,math.pi))
    s.spin=r(0,180); return s
def emit(name,t,pts,ops,hol,ref=None):
    print(f"{name} ; {t} ; "+" ".join(",".join(f"{c:.5f}" for c in p) for p in pts)+" ; "+" ; ".join(ops)+" = "+" ; ".join(hol))
    if ref: refs[name]=ref
def plate(i):
    """a plate, bosses across or near its edge, holes near each other, the edge and the bosses"""
    t=R.choice([0.7,1.1,1.6,2.0]); W,D,h=r(35,50),r(30,45),r(8,12); base=S2('b',0,W,0,D)
    bos=[];holes=[]
    for _ in range(R.choice([0,1,1,2,3])):
        e=R.randrange(4); off=R.uniform(-3,3); u=R.uniform(0.1,0.9); q=R.uniform(4,8)
        x,y=[(u*W,off+ (q if R.random()<.5 else 0)),(u*W,D-off-(q if R.random()<.5 else 0)),(off+(q if R.random()<.5 else 0),u*D),(W-off-(q if R.random()<.5 else 0),u*D)][e]
        bos.append(rnd(round(x,2),round(y,2),2.6+t,8))
    for _ in range(R.choice([0,1,2,2,3,4])):
        if bos and R.random()<.6:   # beside a boss
            b=R.choice(bos).geo(); a=R.uniform(0,2*math.pi); c=b.centroid; l=R.uniform(6,14)
            x,y=c.x+l*math.cos(a),c.y+l*math.sin(a)
        elif holes and R.random()<.4:
            b=R.choice(holes).geo(); a=R.uniform(0,2*math.pi); c=b.centroid; l=R.uniform(6,14); x,y=c.x+l*math.cos(a),c.y+l*math.sin(a)
        else: x,y=R.uniform(4,W-4),R.uniform(4,D-4)
        holes.append(rnd(round(x,2),round(y,2),1.2,4.5))
    U=unary_union([b.geo() for b in bos]) if bos else Polygon()
    H=unary_union([q.geo() for q in holes]) if holes else Polygon()
    B=unary_union([base.geo(),U]).difference(H); U1=U.difference(H)
    if any(q.geo().intersects(U) for q in holes): return False
    o=B.difference(U1)
    if o.geom_type!='Polygon': o=max(o.geoms,key=lambda g:g.area)
    p=o.representative_point(); H2=[h+r(6+2*t,14) for _ in bos]
    if len(set(H2))!=len(H2): return False
    ops=[base.txt('+',0,h)]+[b.txt('+',0,z) for b,z in zip(bos,H2)]+[q.txt('-',-1,h+1) for q in holes]
    hol=[base.txt('+',t,h,-t)]+[b.txt('+',t,z-t,-t) for b,z in zip(bos,H2)]+[q.txt('-',-1,h+0,t) for q in holes]
    hu=unary_union([b.geo(-t) for b in bos]) if bos else Polygon()
    hh=unary_union([q.geo(t) for q in holes]) if holes else Polygon()
    hb=unary_union([base.geo(-t),hu]).difference(hh)
    # the bosses above the plate, by height
    def above(shapes,z0,zs):
        v=0; lev=sorted(set(zs)); a=z0
        for z in lev:
            if z<=a: continue
            v+=unary_union([s for s,q in zip(shapes,zs) if q>=z]).area*(z-a); a=z
        return v
    vol=B.area*h+above([b.geo() for b in bos],h,H2)-hb.area*(h-t)-above([b.geo(-t) for b in bos],h,[z-t for z in H2])
    # only the opened face's own piece is open: the others keep their wall
    others=B.difference(U1); others=[g for g in getattr(others,'geoms',[others]) if not g.equals(o)]
    if others: return False
    gap=min([a.geo(t).distance(b.geo(t)) for k,a in enumerate(holes) for b in holes[:k]]+[9])
    emit(f"plate{seed}-{i}",t,[(p.x,p.y,h)],ops,hol,dict(vol=vol,on=o.difference(hb).area,off=hb.difference(o).area,holesapart=gap,uni=o.is_valid))
    return True
def pocket(i):
    """a pocket's floor with bores and slots through it, near its walls and each other"""
    t=R.choice([0.7,1.1,1.6,2.0]); W,D,h,H=60,50,r(10,14),r(26,32); base=S2('b',0,W,0,D)
    poc=rnd(30,25,8,14); holes=[]
    b=poc.geo()
    for _ in range(R.choice([1,1,2,3])):
        x,y=R.uniform(b.bounds[0],b.bounds[2]),R.uniform(b.bounds[1],b.bounds[3]); q=rnd(round(x,2),round(y,2),1.2,3.5)
        if not b.contains(q.geo()): continue
        if any(q.geo().intersects(o.geo()) for o in holes): continue
        holes.append(q)
    if not holes: return False
    o=b.difference(unary_union([q.geo() for q in holes])); p=o.representative_point()
    if o.geom_type!='Polygon': return False
    hh=unary_union([q.geo(t) for q in holes]); hb=base.geo(-t).difference(hh); up=base.geo(-t).difference(poc.geo(t))
    ops=[base.txt('+',0,H),poc.txt('-',h,H+1)]+[q.txt('-',-1,h+1) for q in holes]
    hol=[base.txt('+',t,H-t,-t),poc.txt('-',h,H+1,t)]+[q.txt('-',-1,h,t) for q in holes]
    vol=base.geo().area*H-b.area*(H-h)-unary_union([q.geo() for q in holes]).area*h-hb.area*(h-t)-up.area*(H-t-h)
    emit(f"pocket{seed}-{i}",t,[(p.x,p.y,h)],ops,hol,dict(vol=vol,on=o.difference(hb).area,off=hb.difference(o).area)); return True
def bar(i):
    """an L, a channel or a T with leaning walls, bores and slots through the foot, on one or two openings"""
    t=R.choice([0.7,1.1,1.6,2.0]); f=r(9,14); L=r(45,60); Z=r(18,28); H=f+r(8+2*t,25)
    def leg(x0,x1):
        a,b=R.choice([0,0,r(-.35,.35)]),R.choice([0,0,r(-.35,.35)]); return (x0,x1,a,b)
    kind=R.choice(['L','C','T']); legs=[]
    if kind=='L': legs=[leg(0,r(9,15))]; 
    elif kind=='C': legs=[leg(0,r(9,13)),leg(L-r(9,13),L)]
    else: a=r(12,20); legs=[leg(a,a+r(9,14))]
    dy=H-f
    G=[]; HG=[]
    ops=[f"+box 0 {L} 0 {f} 0 {Z}"]; opened=[]
    xs=[0]+[v for l in legs for v in l[:2]]+[L]
    spans=[(xs[k],xs[k+1]) for k in range(0,len(xs),2) if xs[k+1]-xs[k]>2*t+1]
    if not spans: return False
    pick=R.sample(spans,min(len(spans),R.choice([1,1,2])))
    if len(pick)>1 : pass
    top=lambda s:f in ()
    hollowfoot=[box(t,t,L-t,f-t)]
    def quad(l,d,y0,y1):
        # the leg between y0 and y1, moved in by d at its sides; the outer side of an L stays upright
        x0,x1,a,b=l
        if x0==0: a=0
        if x1==L: b=0
        s0,s1=d*math.hypot(1,a),d*math.hypot(1,b)
        P=[(x0+s0+a*(y0-f),y0),(x1-s1+b*(y0-f),y0),(x1-s1+b*(y1-f),y1),(x0+s0+a*(y1-f),y1)]
        return Polygon(P)
    def tx(sign,P,z0,z1): return f"{sign}prism {z0:.6f} {z1:.6f} "+" ".join(f"{x:.8f},{y:.8f}" for x,y in list(P.exterior.coords)[:4])
    lq=[quad(l,0,f,H) for l in legs]
    if any(not q.is_valid or q.intersects(p) for k,q in enumerate(lq) for p in lq[:k]): return False
    # the foot of each leg goes down inside the foot, upright below y=f is not wanted: an overlap of the true quad
    ops+= [tx('+',quad(l,0,f-3,H),0,Z) for l in legs]
    if any(quad(l,0,f-3,f).bounds[0]<0 or quad(l,0,f-3,f).bounds[2]>L for l in legs): return False
    sect=unary_union([box(0,0,L,f)]+lq)
    hs=[box(t,t,L-t,f-t)]+[box(max(t,a-0) if a==0 else a, f-t-1e-9, min(L-t,b) if b==L else b, f) for a,b in pick]
    # an opened span reaches t under each leg beside it, along the leg's own inner side
    hsect=unary_union([box(t,t,L-t,f-t)]+[quad(l,t,f-t,H-t) for l in legs]+[box(a-(0 if a else -t), f-t, b-(t if b==L else 0), f) for a,b in pick])
    # under a leaning leg between y=f-t and f the hollow's side is the leg's moved side, only off an unopened span
    fix=[]
    for l in legs:
        q=quad(l,t,f-t,f); lo,hi=q.bounds[0],q.bounds[2]
        left=any(abs(b-l[0])<1e-9 for a,b in pick); right=any(abs(a-l[1])<1e-9 for a,b in pick)
        if left: fix.append(box(l[0],f-t,(q.bounds[0]+q.bounds[2])/2,f))
        if right: fix.append(box((q.bounds[0]+q.bounds[2])/2,f-t,l[1],f))
    hsect=unary_union([hsect]+fix)
    dr=[]; 
    for _ in range(R.choice([0,1,1,2,3])):
        a,b=R.choice(pick); x=r(a+1,b-1); z=r(3,Z-3)
        if R.random()<.6: q=r(1.2,4); dr.append(('c',x,z,q,r(0,180)))
        else: w,hh=r(1.2,4),r(1.2,4); dr.append(('b',x,z,w,hh))
    def g(d,k): return Point(d[1],d[2]).buffer(d[3]+k,quad_segs=2048) if d[0]=='c' else box(d[1]-d[3]-k,d[2]-d[4]-k,d[1]+d[3]+k,d[2]+d[4]+k)
    for k,d in enumerate(dr):
        if not any(box(a,0,b,Z).contains(g(d,0)) for a,b in pick): return False
        if any(g(d,0).intersects(g(e,0)) for e in dr[:k]): return False
    def dt(d,k,y0,y1):
        return f"-cyly {d[1]} 0 {d[2]} {d[3]+k:.6f} {y0:.6f} {y1:.6f} {d[4]}" if d[0]=='c' else f"-box {d[1]-d[3]-k:.6f} {d[1]+d[3]+k:.6f} {y0:.6f} {y1:.6f} {d[2]-d[4]-k:.6f} {d[2]+d[4]+k:.6f}"
    ops+=[dt(d,0,-1,f+1) if True else '' for d in dr]
    # a drill to y=f+1 may cut a leaning leg: keep it to the foot
    legsu=unary_union([quad(l,0,f,f+1.01) for l in legs]) 
    if any(box(d[1]-d[3],f,d[1]+d[3],f+1).intersects(legsu) for d in dr): return False
    polys=[hsect] if hsect.geom_type=='Polygon' else list(hsect.geoms)
    if len(polys)!=1: return False
    hsect=polys[0].simplify(1e-7)
    if hsect.interiors: return False
    hol=[f"+prism {t} {Z-t:.6f} "+" ".join(f"{x:.8f},{y:.8f}" for x,y in list(hsect.exterior.coords)[:-1])]+[dt(d,t,-1,f) for d in dr]
    vol=sect.area*Z-sum(g(d,0).area for d in dr)*f
    dd=unary_union([g(d,t) for d in dr]) if dr else Polygon()
    sec=hsect.intersection(box(-1,f-1e-6,L+1,f-0.5e-6))
    # the hollow: its section over z, less the bores' walls, which end at y=f or at the foot's own hollow top
    def tops(): return None
    ref=None
    emit(f"bar{seed}-{i}",t,[((a+b)/2 if not any(g(d,.3).contains(Point((a+b)/2,z)) for d in dr) else a+.35,f,z) for a,b in pick for z in [Z-.31]],ops,hol,ref); return True
def curved(i):
    """a part turn with a step up at one or both sides of its opened wall, on a cylinder or a cone, holes and slots through it"""
    t=R.choice([0.6,1.0,1.4]); ang=R.choice([90,120,180,250,360,360]); a=r(9,13); R2=r(a+4+t,22); h1=r(5+2*t,12); h2=h1+r(14,26); 
    k=R.choice([0,0,r(-.2,.2)]); b=a+k*(h2-h1); both=R.random()<.4; h3=h2+r(4+2*t,9); s=math.hypot(1,k)
    p=[(0,0),(R2,0),(R2,h1),(a,h1),(b,h2)]+([(b+4+t,h2),(b+4+t,h3),(0,h3)] if both else [(0,h2)])
    x=lambda y:a+k*(y-h1)
    q=[(0,t),(R2-t,t),(R2-t,h1-t),(x(h1-t),h1-t)]+([(x(h2+t),h2+t),(b+4,h2+t),(b+4,h3-t),(0,h3-t)] if both else [(x(h2-t),h2-t),(0,h2-t)])
    ops=[f"+turn {ang} "+" ".join(f"{u:.6f},{v:.6f}" for u,v in p)]
    hol=[f"+turn 360 "+" ".join(f"{u:.6f},{v:.6f}" for u,v in q)]
    H=math.radians(ang)
    if ang<360:
        # the half-space moved in from each flat wall: theta=0 is z=0 (part at z<0), and theta=ang
        far=60
        hol.append(f"{'&' if ang<=180 else '&'}box -{far} {far} -{far} {far} -{far} {-t}" if ang<=180 else "")
        if ang>180: return False
        # the second wall: a box turned about y by ang; the part is at angles below ang
        if ang<180: hol.append(f"&box@y,{ang-180:.6f},0,0,0 -{far} {far} -{far} {far} -{far} {-t}")
        hol=[z for z in hol if z]
    mid=(h1+h2)/2; th=H/2*R.uniform(.8,1.2) if ang<360 else R.uniform(0,2*math.pi)
    # holes: drills along x turned about y to an angle, from outside in to the axis region
    used=[]
    for _ in range(R.choice([0,1,1,2,3])):
        d=R.uniform(.35,.65)*ang if ang<360 else R.uniform(0,360); y=R.choice([r(h1+1.5,h2-1.5),r(h1+2+t,h2-2-t)])
        w=r(1,2.5); y=round(max(h1+w+.2,min(h2-w-.2,y)),3); z=r(1,2.5)
        if any(abs(y-v)<w+u+.1 for v,u in used): continue
        used.append((y,w))
        if R.random()<.7: base=lambda e:f"box@y,{d:.6f},0,0,0 -40 40 {y-w-e:.6f} {y+w+e:.6f} {-z-e:.6f} {z+e:.6f}"
        else: base=lambda e:f"cylx@y,{d:.6f},0,0,0 0 {y} 0 {w+e:.6f} -40 40 {r(0,90) if e==0 else 0}"
        ops.append("-"+base(0)); hol.append("-"+base(t))
    y=h1+R.uniform(.2,.8)*(h2-h1); X=x(y)
    emit(f"curved{seed}-{i}",t,[(X*math.cos(th),y,-X*math.sin(th))],ops,hol); return True
i=0
for k in range(n*30):
    if i>=n: break
    try: ok=globals()[fam](i)
    except Exception: ok=False
    if ok: i+=1
json.dump(refs,open(sys.argv[4],"w"))
