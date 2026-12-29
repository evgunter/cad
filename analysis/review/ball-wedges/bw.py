# balls (poles along y) with holes, against wedges and slabs through the poles, in every operation, held to volumes computed here
from lib import *
from q2 import ball
from n1 import where
import random
scenes={}
X0,Z0=(1.,0.,0.),(0.,0.,1.)
# --- own volumes: slices square to y; a disc cut by convex polygons
def clip(p,q):
    for i in range(len(q)):
        a,b=q[i],q[(i+1)%len(q)]; s=lambda c:(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]); o=[]
        for j in range(len(p)):
            c,e=p[j],p[(j+1)%len(p)]; sc,se=s(c),s(e)
            if sc>=0: o.append(c)
            if (sc>0)!=(se>0) and sc!=se and sc*se<0: t=sc/(sc-se); o.append((c[0]+t*(e[0]-c[0]),c[1]+t*(e[1]-c[1])))
        p=o
        if len(p)<3: return []
    return p
def disc(p,R):     # area of the disc of radius R about 0 inside the convex polygon p (counterclockwise)
    if len(p)<3 or R<=0: return 0.
    A=0.
    for i in range(len(p)):
        a,b=p[i],p[(i+1)%len(p)]; dx,dy=b[0]-a[0],b[1]-a[1]; l2=dx*dx+dy*dy
        if l2==0: continue
        B=a[0]*dx+a[1]*dy; C=a[0]**2+a[1]**2-R*R; D=B*B-l2*C; ts=[0.,1.]
        if D>0: ts+=[t for t in((-B-math.sqrt(D))/l2,(-B+math.sqrt(D))/l2) if 0<t<1]
        ts.sort()
        for t,u in zip(ts,ts[1:]):
            m_=(t+u)/2; M=(a[0]+m_*dx,a[1]+m_*dy); P,Q=(a[0]+t*dx,a[1]+t*dy),(a[0]+u*dx,a[1]+u*dy); cr=P[0]*Q[1]-P[1]*Q[0]
            A+=cr/2 if M[0]**2+M[1]**2<=R*R else R*R*math.atan2(cr,P[0]*Q[0]+P[1]*Q[1])/2
    return A
G=[(-.9602898564975363,.1012285362903763),(-.7966664774136267,.2223810344533745),(-.5255324099163290,.3137066458778873),(-.1834346424956498,.3626837833783620)]; G+=[(-x,w) for x,w in G]
def integ(f,ks):
    s=0.
    for a,b in zip(ks,ks[1:]):
        if b-a<1e-14: continue
        for k in range(24):
            for x,w in G:
                t=(k+(x+1)/2)/24*math.pi-math.pi/2; y=(a+b)/2+(b-a)/2*math.sin(t); s+=f(y)*w/2*math.pi/24*(b-a)/2*math.cos(t)
    return s
ccw=lambda p:p if sum(a[0]*b[1]-a[1]*b[0] for a,b in zip(p,p[1:]+p[:1]))>0 else p[::-1]
BIG=[(-9,-9),(9,-9),(9,9),(-9,9)]
def inside(polys,y0,y1,hole):   # the ball less the hole, inside a prism over each of the disjoint convex polys
    ks=[max(-1,y0),min(1,y1)]+([k for k in hole['ks'] if max(-1,y0)<k<min(1,y1)] if hole else [])
    for p in polys+([hole['at'](k+1e-7) or [] for k in hole['ks'][:-1]] if hole else []):
        for a,b in zip(p,p[1:]+p[:1]):
            for q in (abs(a[0]*b[1]-a[1]*b[0])/math.dist(a,b),math.hypot(*a)):
                if q<1: ks+=[k for k in(math.sqrt(1-q*q),-math.sqrt(1-q*q)) if max(-1,y0)<k<min(1,y1)]
    ks.sort()
    def f(y):
        R=math.sqrt(max(0,1-y*y)); s=0.
        for p in polys:
            p=ccw(p); s+=disc(p,R)
            if hole:
                h=hole['at'](y)
                if h: s-=disc(clip(p,ccw(h)),R)
        return s
    return integ(f,ks)
area=lambda p:abs(sum(a[0]*b[1]-a[1]*b[0] for a,b in zip(p,p[1:]+p[:1])))/2
# --- shapes
def prism(d,p,y0,y1,F=None):   # over p in (x, z), from y0 to y1
    p=ccw(p); b=d.insert(Node.extrude(d.insert(Node.polygon([(L(a),L(c)) for a,c in p])),L(y1-y0))); return b,axes_at((0,y1,0),X0,Z0)
cs=lambda a:(round(math.cos(math.radians(a)),15)+0.,round(math.sin(math.radians(a)),15)+0.)
def wedge(phi,h,far,apex=(0,0)):
    c,s=cs(phi); t=math.tan(math.radians(h)); q=lambda u,v:(apex[0]+u*c-v*s,apex[1]+u*s+v*c); return [q(0,0),q(far,-far*t),q(far,far*t)]
def slab(phi,lo,hi,w=2.):
    c,s=cs(phi); q=lambda u,v:(u*c-v*s,u*s+v*c); return [q(lo,-w),q(hi,-w),q(hi,w),q(lo,w)]
def slot(phi,u0,u1,w,y0,y1):
    c,s=cs(phi); q=lambda u,v:(u*c-v*s,u*s+v*c); p=[q(u0,-w),q(u1,-w),q(u1,w),q(u0,w)]
    return {'mk':lambda d:prism(d,p,y0,y1),'ks':[y0,y1],'at':lambda y:p if y0<y<y1 else None}
def bore(phi,r,u0=-1.5,u1=1.5,y=0.):   # a round hole square to the poles
    c,s=cs(phi); q=lambda u,v:(u*c-v*s,u*s+v*c)
    def at(t):
        if abs(t-y)>=r: return None
        w=math.sqrt(r*r-(t-y)**2); return [q(u0,-w),q(u1,-w),q(u1,w),q(u0,w)]
    return {'mk':lambda d:(d.insert(Node.extrude(d.insert(Node.profile(circle((L(0),L(0)),L(r)))),L(u1-u0))),axes_at((u0*c,y,u0*s),(0,1,0),(-s,0,c) if 1 else 0)),'ks':[y-r,y,y+r],'at':at}
def run(polys,ys=(-1.5,1.5),seam=0,hole=None,pose=None,ops='DEIJUVNM',two=None):
    """D ball-w, E w-ball, I/J both orders of the common part, U/V of the union, N/M one Subtract with hole and wedge, `two`: a second step"""
    from placing import placed
    def comp(f):   # pose after the scene's own frame
        return f
    vb=4*math.pi/3-(4*math.pi/3-inside([BIG],-1,1,hole) if hole else 0); vi=inside(polys,ys[0],ys[1],hole); vw=sum(area(p) for p in polys)*(ys[1]-ys[0]); out={}
    want={'D':vb-vi,'E':vw-vi,'I':vi,'J':vi,'U':vb+vw-vi,'V':vb+vw-vi,'N':vb-vi,'M':vb-vi}
    for op in ops:
        if op in 'NM' and not hole: continue
        d=Doc(); 
        try:
            b=ball(d,a=seam); hs=[placed(d,*hole['mk'](d))] if hole else []; ws=[placed(d,*prism(d,p,*ys)) for p in polys]
            if op in 'NM': n=S(d,b,*(hs+ws if op=='N' else ws+hs))
            else:
                b=S(d,b,*hs) if hs else b
                if pose: o,u,v=pose; T=axes_at(o,u,v); b=placed(d,b,T); ws=[placed(d,w,T) for w in ws]
                if op=='D': n=S(d,b,*ws)
                elif op=='U': n=U(d,b,*ws)
                elif op=='V': n=U(d,*ws,b)
                else:
                    w=ws[0] if len(ws)==1 else U(d,*ws); n=S(d,w,b) if op=='E' else X(d,b,w) if op=='I' else X(d,w,b)
            wh,e=where(d,n)
            if e: out[op]={'ERR':e[-330:]}; continue
            r=sig(d,n); v=float(r['v'].split()[0]) if ' ' in r['v'] else float(r['v'])
            out[op]={'v':v,'want':want[op],'ok':r['ok'],'wt':r['wt'],'mv':r['mv'],'ties':r['ties'],'fev':r['fev'],'n':wh}
        except BaseException as x: out[op]={'ERR':'EXC '+re.sub(r'\s+',' ',str(x))[-300:]}
    return out
R=random.Random(12181); u=lambda a,b:round(R.uniform(a,b),3)
def add(n,**k): scenes[n]=lambda k=k:run(**k)
def hole_(phi):
    k=R.randrange(5)
    if k==0: return None
    if k==1: return slot(phi+R.choice([0,40,90,180,u(0,360)]),-.0+u(.3,.6),1.5,u(.05,.3),*(lambda a:(a,a+u(.1,.4)))(u(-.6,.3)))
    if k==2: return bore(phi+R.choice([0,90,180,u(0,360)]),u(.08,.3))
    if k==3: return bore(phi+R.choice([0,180,u(0,360)]),u(.08,.25),u(.1,.5),1.5,u(-.3,.3))
    return bore(phi+90,u(.08,.2),-1.5,1.5,u(-.4,.4))
def pose_():
    if R.random()<.65: return None
    a,b=[R.gauss(0,1) for _ in range(3)],[R.gauss(0,1) for _ in range(3)]; return (tuple(u(-1,1) for _ in range(3)),tuple(a),tuple(b))
for i in range(110):
    phi=R.choice([0,30,90,135,u(0,360)]); far=u(.35,.95); lim=math.degrees(math.acos(far)); h=u(lim+1,84) if R.random()<.75 and lim<82 else u(8,lim)
    ys=R.choice([(-1.5,1.5),(-1.5,1.5),(-1.5,1.5),(-.4,1.5),(-1.5,.3),(-.5,.45)])
    add(f'w{i}',polys=[wedge(phi,h,far)],ys=ys,seam=R.choice([0,45,90,180,u(0,360)]),hole=hole_(phi),pose=pose_())
for i in range(50):
    phi=R.choice([0,90,u(0,360)]); add(f's{i}',polys=[slab(phi,0.,u(.2,.95),R.choice([2.,1.2]))],seam=R.choice([0,90,phi,phi+90,u(0,360)]),hole=hole_(phi),pose=pose_())
D_=[3e-10,1e-9,1.01e-9,3e-9,1e-8,1.1e-8,1e-7,1e-5,1e-2]
for i,dl in enumerate(D_):
    for sg in (1,-1):
        for sm in (0,70): add(f'band_s{i}{"+-"[sg<0]}{sm}',polys=[slab(20,sg*dl,.7)],seam=sm); add(f'band_w{i}{"+-"[sg<0]}{sm}',polys=[wedge(20,65,.7,(sg*dl,0))],seam=sm)
        add(f'band_v{i}{"+-"[sg<0]}',polys=[wedge(20,65,.7,(0,sg*dl))],seam=70)
for i in range(24):   # two wedges with far faces: across from each other, or side by side, meeting along the poles
    phi=u(0,360); h1,h2=u(55,80),u(55,80); f1,f2=u(math.cos(math.radians(h1))+.03,.95),u(math.cos(math.radians(h2))+.03,.95)
    add(f't{i}',polys=[wedge(phi,h1,f1),wedge(phi+180,h2,f2)],seam=R.choice([phi+90,phi-90,phi,u(0,360)]),ys=R.choice([(-1.5,1.5),(-1.5,1.5),(-.4,1.5)]))

def full(d,n,want,where_=True):
    wh,e=where(d,n)
    if e: return {'ERR':e[-330:]}
    r=sig(d,n); v=float(r['v'].split()[0]) if ' ' in r['v'] else float(r['v']); return {'v':v,'want':want,'ok':r['ok'],'wt':r['wt'],'mv':r['mv'],'ties':r['ties'],'fev':r['fev'],'n':wh}
def steps(phi,h,far,seam,hole=None,ys=(-1.5,1.5)):   # the wedge's piece first, then the far face: the piece's ball face has no seam left
    vi=inside([wedge(phi,h,far)],*ys,hole); vh=inside([wedge(phi,h,4.)],*ys,hole); vb=inside([BIG],-1,1,hole); out={}
    for op in ('cut','keep','far','off','offU'):
        d=Doc()
        try:
            b=ball(d,a=seam); b=S(d,b,placed(d,*hole['mk'](d))) if hole else b; W=placed(d,*prism(d,wedge(phi,h,4.),*ys)); F=placed(d,*prism(d,slab(phi,far,3.,4.),-2,2)); N=placed(d,*prism(d,slab(phi,-3.,far,4.),-2,2))
            if op=='cut': n,w=S(d,X(d,b,W),F),vi
            elif op=='keep': n,w=X(d,X(d,b,W),N),vi
            elif op=='far': n,w=X(d,X(d,b,W),F),vh-vi
            elif op=='off': n,w=S(d,b,X(d,W,N)),vb-vi
            else: n,w=U(d,S(d,b,W),X(d,X(d,b,W),N)),vb-vh+vi
            out[op]=full(d,n,w)
        except BaseException as x: out[op]={'ERR':'EXC '+re.sub(r'\s+',' ',str(x))[-300:]}
    return out
def tilt(phi,h,far,seam,t,az_,at=1.,hole=None):   # the wedge's edge through the point (0,at,0) of the axis, leaning by t degrees; volumes by the sums alone
    vb=inside([BIG],-1,1,hole); p=wedge(phi,h,far); vw=area(p)*6; out={}; c,s=cs(az_); ct,st=cs(t); up=(st*c,ct,st*s)
    # x' = the scene's x turned with up, y' = up
    k=(c*0+0,0,0); xx=(1-st*st*c*c/(1+ct) if ct>-1 else 1,-st*c,-st*st*c*s/(1+ct))
    for op in 'DEIJUV':
        d=Doc()
        try:
            b=ball(d,a=seam); b=S(d,b,placed(d,*hole['mk'](d))) if hole else b; e,_=prism(d,p,-3,3)
            zz=(xx[1]*up[2]-xx[2]*up[1],xx[2]*up[0]-xx[0]*up[2],xx[0]*up[1]-xx[1]*up[0]); w=placed(d,e,axes_at((up[0]*3,at+up[1]*3,up[2]*3),xx,zz))
            n={'D':lambda:S(d,b,w),'E':lambda:S(d,w,b),'I':lambda:X(d,b,w),'J':lambda:X(d,w,b),'U':lambda:U(d,b,w),'V':lambda:U(d,w,b)}[op](); out[op]=full(d,n,None)
        except BaseException as x: out[op]={'ERR':'EXC '+re.sub(r'\s+',' ',str(x))[-300:]}
    vi=[out[o]['v'] for o in 'IJ' if 'v' in out[o]]+[vb-out['D']['v'] if 'v' in out['D'] else None,vw-out['E']['v'] if 'v' in out['E'] else None]+[vb+vw-out[o]['v'] for o in 'UV' if 'v' in out[o]]; vi=[x for x in vi if x is not None]
    if vi:
        g=sorted(vi)[len(vi)//2]
        for o,w in {'D':vb-g,'E':vw-g,'I':g,'J':g,'U':vb+vw-g,'V':vb+vw-g}.items():
            if 'v' in out[o]: out[o]['want']=w
    return out
for i in range(40):
    phi=R.choice([0,90,u(0,360)]); h=u(40,82); lo=math.cos(math.radians(h)); far=u(lo+.02,.96) if R.random()<.8 else u(.3,lo+.02); a=(phi,h,far,R.choice([0,phi,phi+180,u(0,360)])); hh=hole_(phi); y=R.choice([(-1.5,1.5),(-1.5,1.5),(-.4,1.5)])
    scenes[f'step{i}']=lambda a=a,hh=hh,y=y:steps(*a,hh,y)
for i in range(40):
    phi=u(0,360); h=u(50,82); far=u(math.cos(math.radians(h))+.05,.93); a=(phi,h,far,R.choice([phi,phi+180,u(0,360)]),R.choice([2,8,20,u(1,30)]),u(0,360),R.choice([1.,1.,-1.,1.,0.])); hh=hole_(phi)
    scenes[f'tilt{i}']=lambda a=a,hh=hh:tilt(*a,hh)
