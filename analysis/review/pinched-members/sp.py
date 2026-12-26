# splits: every scene is read twice, its plane's normal reversed, and each half of the one held to the other half of the other
from q6 import *
from q2 import ball
import q1,re,random
from placing import moves
scenes=q1.scenes; scenes.clear()
def spl(d,b,o,n,roll=0.):
    n=tuple(c/math.sqrt(sum(x*x for x in n)) for c in n); h=(1,0,0) if abs(n[0])<.8 else (0,1,0)
    u=[h[i]-n[i]*sum(h[k]*n[k] for k in range(3)) for i in range(3)]; l=math.sqrt(sum(x*x for x in u)); u=[x/l for x in u]; v=[n[1]*u[2]-n[2]*u[1],n[2]*u[0]-n[0]*u[2],n[0]*u[1]-n[1]*u[0]]
    c,s=math.cos(roll),math.sin(roll); w=[u[i]*c+v[i]*s for i in range(3)]; v=[v[i]*c-u[i]*s for i in range(3)]
    fr=d.insert(Node.datum(d.world,Placed.unmated(moves(d,axes_at(o,tuple(w),tuple(v)))))); return d.insert(Node.split(b,RoleRead(fr,'xy')))
Q=lambda s:re.sub(r'(\d+):[0-9a-f]{16}',r'\1',s)
def half(ev,d,n,port):
    b=ev.value(n).split()[port]
    if b is None: return None
    w=d.output(n,port); V=[]
    for kind,L_ in (('F',ev.all_faces(w)),('E',ev.all_edges(w)),('V',ev.all_vertices(w))):
        for x in L_:
            t='u' if 'nique' in repr(ev.denotation(w,x)) else 't'; p=None
            if kind=='V' and t=='u':
                try: p=[round(c.meters,6)+0. for c in ev.vertex_position(w,x)]
                except Exception as e: p=str(e)[:40]
            V.append((kind,Q(x),t,p))
    m=b.tessellate(.01*m_); 
    try: b.validate(); ok=True
    except Exception as e: ok=str(e)[:100]
    return dict(n=sorted(V,key=str),c=(m.patch_count,len(m.boundaries)),ok=ok)
m_=m
def read(mk,o,n,then=None):
    r={}
    for k,s in (('+',1),('-',-1)):
        d=Doc(); b=mk(d); x=spl(d,b,o,tuple(s*c for c in n)); ev=evaluate(d)
        if not ev.succeeded(x):
            try: ev.value(x)
            except Exception as e: r[k]=re.sub(r'\s+',' ',str(e))[-400:]
        else: r[k]=[half(ev,d,x,0),half(ev,d,x,1)]
    return r
def sc(name,mk,o,n): scenes[name]=lambda:read(mk,o,n)
B=lambda d,x=2.,y=2.,z=2.:box(d,(-x,x),(-y,y),(0,z))
zc=lambda d,r,x=0.,y=0.,z=-1.,h=4.:cyl(d,r,h,slid(x,y,z))
yc=lambda d,r,x=0.,z=1.:cyl(d,r,6,axes_at((x,-3,z),(0,0,1),(1,0,0)))
seg=lambda d,r,a,x=0.,z=1.:cyl(d,r,6,axes_at((x,-3,z),(math.sin(a),0,math.cos(a)),(math.cos(a),0,-math.sin(a))))
BOD={
 'cross':lambda d:S(d,B(d),zc(d,.6),yc(d,.4)),'crosseq':lambda d:S(d,B(d),zc(d,.5),yc(d,.5)),'cross2':lambda d:S(d,S(d,B(d),zc(d,.6)),yc(d,.4)),
 'crossoff':lambda d:S(d,B(d),zc(d,.6),yc(d,.4,.15)),'graze':lambda d:S(d,B(d),zc(d,.6),yc(d,.4,.4)),'crossu':lambda d:U(d,zc(d,.6,h=4),yc(d,.4)),'crossseam':lambda d:S(d,B(d),zc(d,.6),seg(d,.4,.7)),
 'bore':lambda d:S(d,B(d),zc(d,.6)),'boss':lambda d:U(d,B(d),zc(d,.6,h=5)),'bore2':lambda d:S(d,B(d),zc(d,.6,-.9),zc(d,.6,.9)),'bar3':lambda d:bar_(d,3),'rod':lambda d:zc(d,1,h=3),
 'tilt':lambda d:S(d,B(d),cyl(d,.5,8,axes_at((-1.5,0,-2),(math.cos(.5),0,-math.sin(.5)),(0,1,0)))),
 'ring':lambda d:U(d,ring(d),box(d,(.5,1.6),(-.4,.4),(-.5,.5))),'ringcut':lambda d:S(d,ring(d),box(d,(-3,.8),(-3,3),(-1,1))),
 'cone':lambda d:con(d,0,0,1.2,.6),'ball':lambda d:S(d,B(d),ball(d,.8,(0,0,2))),'block':lambda d:B(d),'step':lambda d:U(d,B(d),box(d,(-1,1),(-2,2),(1,3)))}
def bar_(d,n): b=d.insert(Node.extrude(d.insert(Node.profile(circle_split((L(0),L(0)),L(1),n,Formula.angle_in(20,deg)))),L(3))); return placed(d,b,slid(0,0,-1))
R=random.Random(7)
def rnd(): return tuple(round(R.gauss(0,1),3) for _ in range(3))
for nm,mk in BOD.items():
    P=[((0,0,1),(0,0,1)),((0,0,1),(1,0,0)),((0,0,1),(0,1,0)),((.1,.2,1.),(.6,0,.8)),((.1,.2,1.),(0,.6,.8)),((.1,.2,.9),(.6,.64,.48)),((.6,0,0),(1,0,0)),((.6,0,0),(1,0,.3)),((0,.6,0),(0,1,.3)),((0,.6,2),(0,1,.3)),((0,.6,2),(0,1,-.3)),((0,0,1.4),(0,0,1)),((0,.6,1.4),(0,.5,1)),((2,2,2),(1,1,1)),((2,-2,0),(1,1,.4)),((0,0,2),(.3,.1,1))]
    P+=[(tuple(round(R.uniform(-.7,.7),3) for _ in range(2))+(round(R.uniform(.3,1.7),3),),rnd()) for _ in range(14 if 'cross' in nm or nm in('graze','bore2','bore','tilt') else 7)]
    # tangent to a rim at azimuth a, leaning
    for a in (0,.4,2.,3.141592653589793): 
        for r,z,lean in ((.6,0,.3),(.62,0,.3),(.6,2,-.3)):
            s,c=math.sin(a),math.cos(a); sp,cp=math.sin(lean),math.cos(lean); P.append(((r*c,r*s,z),(c*cp,s*cp,sp)))
    for i,(o,n) in enumerate(P): sc(f'{nm}_{i}',mk,o,n)
# a split of a half, and operations that read the names
def twice(mk,o,n,o2,n2):
    def g():
        out={}
        for k,s in (('+',1),('-',-1)):
            d=Doc(); x=spl(d,mk(d),o,n); y=spl(d,d.output(x,0),o2,tuple(s*c for c in n2)); ev=evaluate(d)
            if ev.succeeded(y): out[k]=[half(ev,d,y,0),half(ev,d,y,1)]
            else:
                try: ev.value(y)
                except Exception as e: out[k]=re.sub(r'\s+',' ',str(e))[-400:]
        return out
    return g
for nm in ('cross','crossoff','bore','bore2','tilt','block','ring','crossu'):
    for i in range(8):
        o,o2=[tuple(round(R.uniform(-.5,.5),3) for _ in range(2))+(round(R.uniform(.5,1.5),3),) for _ in 'ab']
        scenes[f'tw_{nm}_{i}']=twice(BOD[nm],o,rnd(),o2,rnd())
def then(mk,o,n,f):
    def g():
        d=Doc(); x=spl(d,mk(d),o,n); y=f(d,x); return sig(d,y,vol=False)
    return g
G={'uni':lambda d,x:U(d,d.output(x,0),box(d,(-.3,.3),(-3,3),(.8,1.3))),'sub':lambda d,x:S(d,d.output(x,1),box(d,(.2,3),(-3,3),(.8,1.3))),'both':lambda d,x:U(d,d.output(x,0),d.output(x,1)),'mir':lambda d,x:U(d,d.output(x,0),placed(d,d.output(x,0),slid(0,6,0))),'int':lambda d,x:X(d,d.output(x,0),B(d,1.5,1.5,1.7))}
for nm in ('cross','crossoff','bore','tilt'):
    for i,(o,n) in enumerate((((.1,.2,1.),(.6,0,.8)),((.1,.2,.9),(.6,.64,.48)),((.553,.234,0),(.88,.372,.2955)))):
        for k,f in G.items(): scenes[f'th_{nm}_{i}_{k}']=then(BOD[nm],o,n,f)
