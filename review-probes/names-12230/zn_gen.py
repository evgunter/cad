"""scenes for zn.rs. zn_gen.py <set>"""
import sys,math,itertools,random
import numpy as np
out=[]
D=math.pi/180
def rot(ax,deg):
    ax=np.array(ax,float); ax/=np.linalg.norm(ax); a=deg*D; K=np.array([[0,-ax[2],ax[1]],[ax[2],0,-ax[0]],[-ax[1],ax[0],0]])
    return np.eye(3)+math.sin(a)*K+(1-math.cos(a))*K@K
def sq(v): return ' '.join(repr(float(round(x,15)))+'' for x in v)
def frame_z(o,d,turn,ref):
    "profile normal along d, its x at `turn` from ref"
    d=np.array(d,float); d/=np.linalg.norm(d); x=np.array(ref,float); x-=d*(x@d); x/=np.linalg.norm(x); y=np.cross(d,x); c,s=math.cos(turn*D),math.sin(turn*D)
    return o,c*x+s*y,-s*x+c*y
def frame_y(o,d,turn,ref):
    "profile y along d (revolve axis), its x at turn from ref"
    d=np.array(d,float); d/=np.linalg.norm(d); x=np.array(ref,float); x-=d*(x@d); x/=np.linalg.norm(x); y=np.cross(d,x); c,s=math.cos(turn*D),math.sin(turn*D)
    return o,c*x+s*y,d
G=np.eye(3); T=np.zeros(3)
def fr(f):
    o,x,y=f; return ' '.join(sq(v) for v in (G@np.array(o,float)+T,G@np.array(x,float),G@np.array(y,float)))
X,Y,Z=(1,0,0),(0,1,0),(0,0,1)
def rod(i,c,d,turn,r,h,ref): c=np.array(c,float); d=np.array(d,float); d/=np.linalg.norm(d); return f'rod {i} {fr(frame_z(c-d*h/2,d,turn,ref))} {r!r} {h!r}'
def rev(i,c,d,turn,pts,ref): return f'rev {i} {fr(frame_y(c,d,turn,ref))} '+' '.join(f'{a!r},{b!r},{k!r}' for a,b,k in pts)
def ext(i,c,d,turn,h,pts,ref): return f'ext {i} {fr(frame_z(c,d,turn,ref))} {h!r} '+' '.join(f'{a!r},{b!r},{k!r}' for a,b,k in pts)
ball=lambda i,c,r,d=Z,turn=0,ref=X: rev(i,c,d,turn,[(0.,-r,1.),(0.,r,0.)],ref)
torus=lambda i,c,R,r,d=Z,turn=0,ref=X: f'torus {i} {fr(frame_y(c,d,turn,ref))} {R!r} {r!r}'
cone=lambda i,c,d,r,h,turn=0,ref=X: rev(i,c,d,turn,[(0.,0.,0.),(r,0.,0.),(0.,h,0.)],ref)
frustum=lambda i,c,d,r0,r1,h,turn=0,ref=X: rev(i,c,d,turn,[(0.,0.,0.),(r0,0.,0.),(r1,h,0.),(0.,h,0.)],ref)
pipe=lambda i,c,d,r,b,h,turn=0,ref=X: rev(i,np.array(c,float)-np.array(d,float)*h/2,d,turn,[(b,0.,0.),(r,0.,0.),(r,h,0.),(b,h,0.)],ref)
box=lambda i,c,d,turn,a,b,h,ref: ext(i,c,d,turn,h,[(-a,-b,0.),(a,-b,0.),(a,b,0.),(-a,b,0.)],ref)
def scene(name,solids,asks): out.append('scene '+name); out.extend(solids); out.extend(asks)
ALL=lambda a='a',b='b':[f'I =Iab {a} {b}',f'I =Iba {b} {a}',f'U =Uab {a} {b}',f'U =Uba {b} {a}',f'S =Sab {a} {b}',f'S =Sba {b} {a}']
which=sys.argv[1]
if which=='pairs':
    for g,(R0,T0) in enumerate([(np.eye(3),np.zeros(3)),(rot((1,2,3),37),np.array([.3,-.7,1.1]))]):
        G,T=R0,T0
        for tz,ty in [(0,0),(0,45),(90,90),(45,45),(20,70),(180,0),(90,0),(0,1e-7)]:
            scene(f'rods_{g}_{tz}_{ty}',[rod('a',(0,0,0),Z,tz,.6,4.,X),rod('b',(0,0,0),Y,ty,.6,4.4,X)],ALL())
        for ang in (60,30):
            d=(0,math.sin(ang*D),math.cos(ang*D))
            for tz,ty in [(0,0),(0,45),(90,90),(45,45)]: scene(f'slant{ang}_{g}_{tz}_{ty}',[rod('a',(0,0,0),Z,tz,.6,6.,X),rod('b',(0,0,0),d,ty,.6,6.4,X)],ALL())
    G,T=np.eye(3),np.zeros(3)
elif which=='touch':
    s2=math.sqrt(2)
    for tz,ty in [(0,0),(0,45),(90,90),(45,45)]:
        # equal cones / frusta crossing, each about the ball of radius .6: walls touch at two points
        k=.2; a=math.atan(k); r=lambda z:.6/math.cos(a)-k*z
        scene(f'frusta_{tz}_{ty}',[frustum('a',(0,0,-1.5),Z,r(-1.5),r(1.5),3.,tz,X),frustum('b',(0,-1.5,0),Y,r(-1.5),r(1.5),3.,ty,X)],ALL())
        scene(f'frustum_rod_{tz}_{ty}',[frustum('a',(0,0,-1.5),Z,r(-1.5),r(1.5),3.,tz,X),rod('b',(0,0,0),Y,ty,.6,4.,X)],ALL())
        # pipes of one size: outer walls touch at two points, bores at two
        scene(f'pipes_{tz}_{ty}',[pipe('a',(0,0,0),Z,.6,.4,4.,tz,X),pipe('b',(0,0,0),Y,.6,.4,4.4,ty,X)],ALL())
        scene(f'pipe_rod_{tz}_{ty}',[pipe('a',(0,0,0),Z,.6,.4,4.,tz,X),rod('b',(0,0,0),Y,ty,.6,4.4,X)],ALL())
        scene(f'pipe_borerod_{tz}_{ty}',[pipe('a',(0,0,0),Z,.6,.4,4.,tz,X),rod('b',(0,0,0),Y,ty,.4,4.4,X)],ALL())
        # Viviani: a rod inside a ball touches it at one point
        scene(f'viviani_{tz}_{ty}',[ball('a',(0,0,0),1.,Z,tz,X),rod('b',(.5,0,0),Z,ty,.5,4.,X)],ALL())
        scene(f'viviani_side_{tz}_{ty}',[ball('a',(0,0,0),1.,Y,tz,X),rod('b',(.5,0,0),Z,ty,.5,4.,X)],ALL())
        # ball of the rod's radius (touch along a circle)
        scene(f'ball_in_rod_{tz}_{ty}',[ball('a',(0,0,0),.6,Y,tz,X),rod('b',(0,0,0),Z,ty,.6,4.,X)],ALL())
        # a flat through a torus that touches it at two points (Villarceau), and one at one point
        v=math.asin(.3/1.); n=(math.sin(v),0,math.cos(v)); 
        scene(f'villarceau_{tz}_{ty}',[torus('a',(0,0,0),1.,.3,Z,tz,Y),box('b',(0,0,0),n,ty,3.,3.,2.,Y)],ALL())
        scene(f'torus_flat_{tz}_{ty}',[torus('a',(0,0,0),1.,.3,Z,tz,X),box('b',(.7,0,0),X,ty,3.,3.,2.,Y)],ALL())
        # a rod down through a torus: touches inside
        scene(f'torus_rod_{tz}_{ty}',[torus('a',(0,0,0),1.,.3,Z,tz,X),rod('b',(1.,0,0),Z,ty,.3,4.,X)],ALL())
        scene(f'torus_rod2_{tz}_{ty}',[torus('a',(0,0,0),1.,.3,Z,tz,X),rod('b',(0,0,0),X,ty,.3,4.,Y)],ALL())
        # half a rod against a whole one, and its mirror
        hp=[(-.6,0.,0.),(.6,0.,1.)]
        for m in (0,180): scene(f'half{m}_{tz}_{ty}',[ext('a',(0,0,-2),Z,tz+m,4.,hp,X),rod('b',(0,0,0),Y,ty,.6,4.4,X)],ALL())
        # rods with flats milled at the touch
        scene(f'flat_{tz}_{ty}',[rod('r',(0,0,0),Z,tz,.6,4.,X),box('f',(0.5,0,0),X,0,1.,3.,1.,Y),'S a r f',rod('b',(0,0,0),Y,ty,.6,4.4,X)],ALL())
        # the touch at another feature's face: a rod whose end cap runs through the touch points
        scene(f'end_{tz}_{ty}',[rod('a',(0,0,1),Z,tz,.6,2.,X),rod('b',(0,0,0),Y,ty,.6,4.4,X)],ALL())
elif which=='many':
    for t in itertools.product([0,45],[0,45],[0,45]):
        rs=[rod('a',(0,0,0),Z,t[0],.6,4.,X),rod('b',(0,0,0),Y,t[1],.6,4.4,X),rod('c',(0,0,0),X,t[2],.6,4.8,Y)]
        n='_'.join(map(str,t))
        scene('tri_'+n,rs,['I =Iabc a b c','I =Icba c b a','I =Ibca b c a','I p a b','I =Ipc p c','I =Icp c p','U =Uabc a b c','U =Ucba c b a','U =Ubac b a c','U q a b','U =Uqc q c','S =Sabc a b c','S =Sacb a c b','S =Scab c a b'])
    for t in [(0,0),(45,45),(0,45),(90,90)]:
        n=f'{t[0]}_{t[1]}'
        rs=[rod('a',(0,0,0),Z,t[0],.6,8.,X),rod('b',(0,0,-2),Y,t[1],.6,4.4,X),rod('c',(0,0,2),Y,t[1],.6,4.8,X)]
        scene('ladder_'+n,rs,['U =Uabc a b c','U =Ucba c b a','U =Ubca b c a','U m b c','I =Iam a m','I =Ima m a','S =Sabc a b c','S =Sacb a c b','U =Uam a m'])
        # a rod of tied parts: what two rods leave, against a third
        rs=[rod('a',(0,0,0),Z,t[0],.6,4.,X),rod('b',(0,0,0),Y,t[1],.6,4.4,X),box('k',(0,0,0),X,0,2.,2.,2.,Y),box('l',(0,-2,-2),Z,0,2.,2.,4.,X)]
        scene('halved_'+n,rs,['I p a b','I =Ipk p k','I =Ikp k p','S =Spk p k','S =Spl p l','I =Iabk a b k','I =Ikba k b a','I =Iabl a b l','U =Upk p k','S =Skp k p'])
elif which=='least':
    B=lambda i,x,s=1: ext(i,(x,0,0),X,0,2.,[(-2.,-2.,0.),(2.,-2.,0.),(2.,2.,0.),(-2.,2.,0.)],Y)
    for tz,ty in itertools.product((0,30,45,90,180),(0,30,45,90)):
        rs=[rod('a',(0,0,0),Z,tz,.6,4.,X),rod('b',(0,0,0),Y,ty,.6,4.4,X),B('k',0.),B('m',.2),B('n',-2.),B('f',.5),box('z',(0,0,.1),Z,0,2.,2.,2.,X)]
        A=[]
        for t in ('k','m','n','z'): A+=[f'I =I{"".join(p)} '+' '.join(p) for p in itertools.permutations(['a','b',t])]
        A+=['S j a f','I =Ijb j b','I =Ibj b j','S =Sabk a b k','S =Sakb a k b','I w a k','I =Iwb w b','I =Ibw b w','U =Uwb w b','S =Sbw b w']
        scene(f'least_{tz}_{ty}',rs,A)
elif which=='tori':
    for tz,ty in [(0,0),(0,45),(90,90),(45,45),(90,0)]:
        n=f'{tz}_{ty}'; v=math.asin(.3)
        t=torus('a',(0,0,0),1.,.3,Z,tz,Y)
        scene('villarceau_'+n,[t,box('b',(0,0,0),(math.sin(v),0,math.cos(v)),ty,3.,3.,2.,Y)],ALL())
        scene('inflat_'+n,[t,box('b',(.7,0,0),X,ty,3.,3.,2.,Y)],ALL())
        scene('fitrod_'+n,[t,rod('b',(1.,0,0),Z,ty,.3,4.,X)],ALL())
        scene('eyerod_'+n,[t,rod('b',(0,0,0),Y,ty,.3,4.,X)],ALL())
        scene('waist_'+n,[t,rod('b',(0,0,0),X,ty,.7,4.,Y)],ALL())
        scene('twotori_'+n,[t,torus('b',(1.,0,0),1.,.3,Y,ty,X)],ALL())
        scene('conecone_'+n,[cone('a',(0,0,-1.),Z,1.,2.,tz,X),cone('b',(0,-1.,0),Y,1.,2.,ty,X)],ALL())
        B=ext('k',(0,0,0),X,0,2.,[(-2.,-2.,0.),(2.,-2.,0.),(2.,2.,0.),(-2.,2.,0.)],Y)
        P=lambda i,d_,turn,L: pipe(i,(0,0,0),d_,.6,.4,L,turn,X)
        scene('pipehalf_'+n,[P('a',Z,tz,4.),P('b',Y,ty,4.4),B],['I =Iakb a k b','I =Ikab k a b','I =Iabk a b k','I h a k','I =Ihb h b','U =Uhb h b','S =Sbh b h','S =Sabk a b k'])
elif which=='blocks':
    q=random.Random(17); u=lambda a,b:round(q.uniform(a,b),2)
    for k in range(int(sys.argv[2])):
        G=np.eye(3) if q.random()<.7 else rot((u(-1,1),u(-1,1),1),u(0,90))
        tz,ty=q.choice([0,0,30,45,90,135,180,200]),q.choice([0,0,30,45,90,120,180])
        def bl(i):
            d=q.choice([X,(-1,0,0),X,(-1,0,0),Z,Y,(1,0,1),(1,1,0)]); o=q.choice([-.7,-.3,0.,.1,.4]); ref=Y if d!=Y else X
            return box(i,np.array(d,float)/np.linalg.norm(d)*o,d,q.choice([0,0,20]),2.5,2.5,3.,ref)
        A=[f'I =I{"".join(p)} '+' '.join(p) for p in itertools.permutations('abk')]
        A+=['I p a b','I =Ipk p k','I =Ikp k p','S =Spk p k','I w a k','I =Iwb w b','I =Ibw b w','I v b k','I =Iva v a','U =Uabk a b k','S =Sabk a b k','S =Sakb a k b','I =Iab a b']
        scene(f'blocks{k}_{tz}_{ty}',[rod('a',(0,0,0),Z,tz,.6,4.,X),rod('b',(0,0,0),Y,ty,.6,4.4,X),bl('k')],A)
elif which=='moves':
    # an edit of the block, a slot or the radius, with the rods still
    for tz,ty in [(0,0),(0,90),(180,0),(90,0),(45,0),(0,30)]:
        for lab,(x0,x1,r,h) in dict(base=(-2,2,.6,4.),right=(-.3,2,.6,4.),left=(-2,.3,.6,4.),right2=(.2,2,.6,4.),left2=(-2,-.2,.6,4.),cut=(-.5,.5,.6,4.),thick=(-2,2,.7,4.),long=(-2,2,.6,5.)).items():
            rs=[rod('a',(0,0,0),Z,tz,r,h,X),rod('b',(0,0,0),Y,ty,r,4.4,X),box('k',(x0,0,0),X,0,2.5,2.5,float(x1-x0),Y)]
            scene(f'moves_{tz}_{ty}_{lab}',rs,[f'I =I{"".join(p)} '+' '.join(p) for p in itertools.permutations('abk')])
elif which=='edit':
    for tz,ty in [(0,0),(45,0),(0,45),(45,45),(90,90)]:
        base=dict(r1=.6,r2=.6,h1=4.,h2=4.4,dz=0.,tz=tz,ty=ty,c=0.)
        for lab,ch in [('base',{}),('thick',dict(r1=.7,r2=.7)),('long',dict(h1=5.)),('slid',dict(dz=.5)),('thin1',dict(r1=.59)),('thin2',dict(r2=.59)),('turn1',dict(tz=tz+1)),('turn2',dict(ty=ty+1)),('turnm',dict(tz=tz-1)),('half',dict(tz=tz+180)),('half2',dict(ty=ty+180)),('off',dict(c=.01)),('offm',dict(c=-.01)),('turn90',dict(tz=tz+90)),('turn170',dict(tz=tz+170))]:
            p={**base,**ch}
            scene(f'edit_{tz}_{ty}_{lab}',[rod('a',(p['c'],0,p['dz']),Z,p['tz'],p['r1'],p['h1'],X),rod('b',(0,0,0),Y,p['ty'],p['r2'],p['h2'],X)],ALL())
elif which=='plain':
    q=random.Random(5); u=lambda a,b:round(q.uniform(a,b),2)
    for k in range(int(sys.argv[2])):
        G=np.eye(3) if q.random()<.6 else rot((u(-1,1),u(-1,1),1),u(0,90))
        def s(i):
            c=(u(-.4,.4),u(-.4,.4),u(-.4,.4)) if q.random()<.6 else (0,0,0); d=q.choice([X,Y,Z]); ref=Y if d==X else X; r=q.choice([.4,.5,.6]); t=q.choice([0,30,45,90])
            return q.choice([lambda:rod(i,c,d,t,r,3.,ref),lambda:rod(i,c,d,t,r,3.,ref),lambda:box(i,np.array(c)-np.array(d)*.6,d,t,r,q.choice([.4,.5]),1.2,ref),lambda:ball(i,c,r+.2,d,t,ref),lambda:pipe(i,c,d,r,r-.15,3.,t,ref),lambda:frustum(i,np.array(c)-np.array(d)*.6,d,r,r-.2,1.3,t,ref)])()
        scene(f'plain{k}',[s('a'),s('b'),s('c')],ALL()+['U =Uabc a b c','U =Ucab c a b','I =Iabc a b c','S =Sabc a b c'])
if __name__=='__main__': print('\n'.join(out))
