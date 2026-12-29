# balls (poles along y) with round holes off the centre, straight, slanted and tapered, against flats, in every operation, order, seam and pose
import bw
from bw import *
from bw import full,pose_
scenes={}
R=random.Random(12210); u=lambda a,b:round(R.uniform(a,b),3)
dot=lambda a,b:sum(x*y for x,y in zip(a,b)); cr=lambda a,b:(a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0])
def unit(a): n=math.sqrt(dot(a,a)); return tuple(x/n for x in a)
def basis(a): h=(1,0,0) if abs(a[0])<.7 else (0,1,0); p=unit(cr(a,h)); return p,cr(a,p)
def dirn(phi,psi): p,s=math.radians(phi),math.radians(psi); return (math.cos(s)*math.cos(p),math.sin(s),math.cos(s)*math.sin(p))
GL=[(.5+.5*x,w/2) for x,w in G]
class Hole:   # axis a through e; radius r at e and growing by `t` a unit along a; from s0 to s1 along a
    def __init__(q,a,e,r,t=0.,s0=-1.6,s1=1.6): q.a,q.e,q.r,q.t=unit(a),e,r,t; k=-(r-.03)/t if t else 0; q.s0,q.s1=(max(s0,k),s1) if t>0 else (s0,min(s1,k)) if t<0 else (s0,s1); q.p,q.v=basis(q.a)
    def mk(q,d):
        rr=lambda s:q.r+q.t*s
        o=tuple(c+q.s0*x for c,x in zip(q.e,q.a))
        if q.t==0: return placed(d,d.insert(Node.extrude(d.insert(Node.profile(circle((L(0),L(0)),L(q.r)))),L(q.s1-q.s0))),axes_at(o,q.p,q.v))
        return rev(d,[(0,0),(rr(q.s0),0),(rr(q.s1),q.s1-q.s0),(0,q.s1-q.s0)],axes_at(o,q.p,q.a))
    def vol(q,flats):   # of the ball and the hole, past all of `flats` (n, f): n.x > f
        N,M=14,144; s=0.
        for k in range(N):
            for gx,gw in GL:
                rho=(k+gx)/N
                for j in range(M):
                    th=2*math.pi*(j+.5)/M; w=tuple(rho*(math.cos(th)*a+math.sin(th)*b) for a,b in zip(q.p,q.v))
                    # x(s) = e + s a + (r + t s) w
                    A=tuple(a+q.t*c for a,c in zip(q.a,w)); B=tuple(e+q.r*c for e,c in zip(q.e,w)); aa,bb,cc=dot(A,A),dot(A,B),dot(B,B)-1; D=bb*bb-aa*cc
                    if D<=0: continue
                    D=math.sqrt(D); lo,hi=max(q.s0,(-bb-D)/aa),min(q.s1,(-bb+D)/aa)
                    for n,f in flats:
                        c1,c0=dot(n,A),dot(n,B)-f
                        if abs(c1)<1e-15:
                            if c0<0: hi=lo
                        elif c1>0: lo=max(lo,-c0/c1)
                        else: hi=min(hi,-c0/c1)
                    if hi>lo: F=lambda x:(q.r*q.r*x+q.r*q.t*x*x+q.t*q.t*x**3/3); s+=(F(hi)-F(lo))*rho*gw/N*2*math.pi/M
        return s
def cap(f): return math.pi*(1-f)**2*(2+f)/3
def flat(d,n,f):   # a box past the plane n.x = f
    p,v=basis(n); q=d.insert(Node.polygon([(L(a),L(b)) for a,b in((-2,-2),(2,-2),(2,2),(-2,2))])); return placed(d,d.insert(Node.extrude(q,L(2.))),axes_at(tuple(f*x for x in n),p,v))
def run(holes,flats,seam=0,pose=None,ops='DEIJUVNM'):
    out={}; hv=[h.vol([]) for h in holes]; hc=[[h.vol([fl]) for h in holes] for fl in flats]; vb=4*math.pi/3-sum(hv); vc=[cap(f)-sum(c) for (n,f),c in zip(flats,hc)]; vi=sum(vc); vw=32.*len(flats)
    if len(flats)>1: ops=[o for o in ops if o in 'DNM']
    want={'D':vb-vi,'E':vw-vi,'I':vi,'J':vi,'U':vb+vw-vi,'V':vb+vw-vi,'N':vb-vi,'M':vb-vi}
    for op in ops:
        d=Doc()
        try:
            b=ball(d,a=seam); hs=[h.mk(d) for h in holes]; ws=[flat(d,*f) for f in flats]
            if op in 'NM': n=S(d,b,*(hs+ws if op=='N' else ws+hs))
            else:
                b=S(d,b,*hs)
                if pose: T=axes_at(*pose); b=placed(d,b,T); ws=[placed(d,w,T) for w in ws]
                n={'D':lambda:S(d,b,*ws),'E':lambda:S(d,ws[0],b),'I':lambda:X(d,b,ws[0]),'J':lambda:X(d,ws[0],b),'U':lambda:U(d,b,ws[0]),'V':lambda:U(d,ws[0],b)}[op]()
            out[op]=full(d,n,want[op])
        except BaseException as x: out[op]={'ERR':'EXC '+re.sub(r'\s+',' ',str(x))[-300:]}
    return out
def add(n,**k): scenes[n]=lambda k=k:run(**k)
def hole(a,off,r,**k):   # the axis passes the centre at `off`
    p,v=basis(unit(a)); t=R.uniform(0,2*math.pi); return Hole(a,tuple(off*(math.cos(t)*x+math.sin(t)*y) for x,y in zip(p,v)),r,**k)
def near_dir(n,deg): p,v=basis(n); t=R.uniform(0,2*math.pi); m_=math.tan(math.radians(deg)); return unit(tuple(a+m_*(math.cos(t)*x+math.sin(t)*y) for a,x,y in zip(n,p,v)))
i=0
for kind,N in (('in',14),('side',22),('thru',16),('taper',22),('two',18),('askew',14),('pole',8),('flats',12)):
    for _ in range(N):
        phi,psi=u(0,360),R.choice([0,0,u(-50,50)]); n=dirn(phi,psi); f=u(.35,.9); w=math.sqrt(1-f*f); fl=[(n,f)]; tp=R.choice([.05,.12,-.08,.2]) if kind=='taper' else 0.
        mk=lambda a,off,r,blind:hole(a,off,r,t=tp,s0=u(.1,.4) if blind else -1.5,s1=1.5)
        if kind=='in': r=u(.05,min(.25,w*.35)); hs=[mk(n,u(.02,max(.03,w-r-.05)),r,R.random()<.6)]
        elif kind=='side': hs=[mk(near_dir(tuple(-x for x in n) if R.random()<.5 else unit(cr(n,(.3,.5,.8))),u(0,35)),u(.05,.6),u(.05,.25),True)]
        elif kind in('thru','askew'): hs=[mk(near_dir(n,u(0,85)) if kind=='askew' else dirn(u(0,360),R.choice([0,u(-60,60)])),u(.05,.6),u(.05,.22),False)]
        elif kind=='taper': hs=[mk(near_dir(n,u(0,20)) if R.random()<.4 else dirn(u(0,360),u(-50,50)),u(.05,.4),u(.08,.16),R.random()<.6)]
        elif kind=='two': a=dirn(u(0,360),u(-30,30)); hs=[mk(a,u(.1,.4),u(.05,.12),True),mk(tuple(-x for x in a),u(.1,.4),u(.05,.12),True)]
        elif kind=='pole': hs=[mk((0,1,0),u(.0,.12),u(.15,.3),R.random()<.5)]
        else: hs=[mk(dirn(u(0,360),u(-40,40)),u(.05,.5),u(.05,.2),R.random()<.6)]; fl=[(n,max(f,.72)),(tuple(-x for x in n),u(.72,.92))]
        P=pose_() if R.random()<.5 else None
        for k,s in enumerate((phi,u(0,360),R.choice([phi+180,phi+90,u(0,360)]))): add(f'{kind}{i}_{k}',holes=hs,flats=fl,seam=s,pose=P)
        i+=1
