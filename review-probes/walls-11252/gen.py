"""gen.py slit|stack <n>: a bored block in two sides, with slits on the bore open or closed by level; stacked rods and collars with prisms and slabs"""
import sys,os; H=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,H+'/../names-12230'); WH=sys.argv[1]; N=int(sys.argv[2]); sys.argv=['x','none']
from zn_gen import *
import zn_gen
which=WH; q=random.Random(5)
def pr(i,pts,z0,z1): return f'ext {i} {fr(((0.,0.,z0),X,Y))} {z1-z0!r} '+' '.join(f'{p[0]!r},{p[1]!r},{(p[2] if len(p)>2 else 0.)!r}' for p in pts)
def bx(i,x0,x1,y0,y1,z0,z1): return pr(i,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1)
def cyl(i,cx,cy,r,z0,z1,turn=0): return f'rod {i} {fr(((cx,cy,z0),)+tuple(tuple(v) for v in (rot(Z,turn)@np.array(X,float),rot(Z,turn)@np.array(Y,float))))} {r!r} {z1-z0!r}'
P=lambda r,a:(r*math.cos(a*D),r*math.sin(a*D))
def orders(ids,n):
    a=list(itertools.permutations(ids)); return a if len(a)<=n else [tuple(ids),tuple(ids[::-1])]+q.sample(a,n-2)
def U(ids,n): return list(dict.fromkeys(f'U =U{"".join(o)} {" ".join(o)}' for o in orders(ids,n)))
POSES=[np.eye(3),rot((1,2,3),37)]
if which=='starts':
    fr1=lambda i,z0,z1,turn: frustum(i,(0,0,z0),Z,1.+z0*.25,1.+z1*.25,z1-z0,turn,X)
    for k in range(N):
        zn_gen.G=q.choice([np.eye(3),rot((1,2,3),37)]); kind=q.choice(['rods3','rods3','rods2','cones','rodcone','rods3s']); st=[q.choice([0,20,60,140,200,300]) for _ in range(3)]; S=[]; A=[]; ids='ab'
        if kind[:4]=='rods':
            S=[cyl('a',0,0,1.,0.,1.,st[0]),cyl('b',0,0,1.,.7,1.6,st[1])]
            if '3' in kind: S.append(cyl('c',0,0,1.,q.choice([1.6,1.3,.9,.4]),2.2,st[2])); ids+='c'
        elif kind=='cones': S=[fr1('a',0.,1.,st[0]),fr1('b',.6,1.8,st[1])]
        else: S=[cyl('a',0,0,1.,0.,1.,st[0]),frustum('b',(0,0,q.choice([1.,.8])),Z,1.,.6,1.,st[1],X)]
        # a post over a rim's start, beside it, or ending on the line of a start; a pocket that interrupts a rim
        at=q.choice(st[:len(ids)]); az=at+q.choice([0,0,17,-17,90]); c,sn=math.cos(az*D),math.sin(az*D); w=q.choice([.3,.17])
        sq=[(x*c-y*sn,x*sn+y*c) for x,y in ((.5,-w),(1.5,-w),(1.5,w),(.5,w))]; z0=q.choice([0.,-.2,.5,.8]); S.append(pr('p',sq,z0,q.choice([2.5,1.2,1.0,.9 if z0<.8 else 1.3])))
        if q.random()<.5: # one wall of the post through the start itself
            sq=[P(1.,at),P(2.,at),P(2.,at+30),P(1.,at+40)] if kind!='cones' else sq; S[-1]=pr('p',sq,z0,2.5)
        asks=U(ids+'p',8)+['U w '+' '.join(ids),'S =Swp w p']
        if q.random()<.5:
            az+=q.choice([0,8]); c,sn=math.cos(az*D),math.sin(az*D); S.append(pr('g',[(x*c-y*sn,x*sn+y*c) for x,y in ((.8,-.1),(1.3,-.1),(1.3,.1),(.8,.1))],.6,q.choice([1.1,1.8]))); asks+=['S =Swg w g','S =Swgp w g p','S =Swpg w p g','S ag a g','U =Uagb ag b','U =Ubag b ag']
        scene(f'st{k}_{kind}_{"_".join(map(str,st[:len(ids)]))}',S,asks)
    N=0
if which=='least':
    for a_ in ('rod','pipe'):
        for ta,tb in ((0,0),(0,200),(0,60),(200,0),(60,60),(200,200),(0,45),(20,200)):
            for ov in (.3,0.):
                for pn,pp in {'in':[P(1.3,-15),P(1.3,15),P(.3,30),P(.3,-30)],'edge':[P(1.,0),P(2.,-20),P(2.,20)],'box':[(.5,-.3),(1.5,-.3),(1.5,.3),(.5,.3)]}.items():
                    for z0,z1 in ((0.,2.5),(.5,1.2),(.3,1.3)):
                        S=[cyl('ao',0,0,1.,0.,1.,ta),cyl('ai',0,0,.5,-1.,2.,0)] if a_=='pipe' else [cyl('a',0,0,1.,0.,1.,ta)]
                        S+=[cyl('b',0,0,1.,1.-ov,1.6,tb),pr('p',pp,z0,z1)]
                        scene(f'l_{a_}_{ta}_{tb}_{ov}_{pn}_{z0}_{z1}',S,(['S a ao ai'] if a_=='pipe' else [])+U('abp',6)+['U w a b','S =Swp w p'])
    N=0
for k in range(N):
    zn_gen.G=q.choice(POSES)
    if which=='slit':
        # the bore about z, radius 1, in a block; keel on the ruling at angle 0; the V opens to +x
        tn=q.choice([0,120,200,40]); S=[bx('B0',-4.,6.,-4.,4.,0.,4.),cyl('h',0.,0.,1.,-1.,5.,tn)]; A=['S B B0 h']; far=q.choice([180,180,150])
        c=P(9.,far); w=q.choice([.6,1.]); V=[(1.,0.),(7.,-6*w),(7.,6*w)]
        S+=[pr('ua',[(1.,0.),(7.,6*w),(7.,9.),(-9.,9.),c,(0.,0.)] if far==180 else [(1.,0.),(7.,6*w),(7.,9.),(-9.,9.),c,(0.,0.)],-1.,5.),pr('la',[(1.,0.),(0.,0.),c,(-9.,-9.),(7.,-9.),(7.,-6*w)],-1.,5.)]
        A+=['I a B ua','I b B la']; ids='ab'; lv=q.choice([[(0.,1.),(2.,4.)],[(0.,1.5),(2.,3.),(3.5,4.)],[(0.,4.)],[(0.,1.)],[(1.,2.)],[(1.,2.),(3.,4.)],[]]); 
        for j,(z0,z1) in enumerate(lv): i='cde'[j]; S.append(pr(i+'v',V,z0-1 if z0==0 else z0,z1+1 if z1==4 else z1)); A.append(f'I {i} B {i}v'); ids+=i
        if q.random()<.35: S.append(q.choice([bx('p',-3.,-.5,-.4,.4,1.,2.),bx('p',-1.5,1.5,-2.,2.,-1.,0.),bx('p',.8,2.,-.3,.3,2.2,2.8)])); ids+='p'
        scene(f'slit{k}_{len(lv)}_{far}{"p" if "p" in ids else ""}',S,A+U(ids,10))
    else:
        S=[];A=[];ids=''; z=0.; m=q.choice([1,2,3])
        for j in range(m):
            i='abc'[j]; h=q.choice([1.,.6,1.4]); ov=q.choice([0,0,0,.3]) if j else 0; kd=q.choice(['rod','rod','pipe','half','third'])
            if kd=='rod': S.append(cyl(i,0.,0.,1.,z-ov,z+h,q.choice([0,60,200]))); ids+=i
            elif kd=='pipe': S+=[cyl(i+'o',0.,0.,1.,z-ov,z+h,q.choice([0,60])),cyl(i+'i',0.,0.,.5,z-1,z+h+1)]; A.append(f'S {i} {i}o {i}i'); ids+=i
            else:
                n=2 if kd=='half' else 3; a0=q.choice([0,25,90]); b=math.tan(math.pi/2/n)
                for t in range(n): i2=i.upper() if t==0 else i+'uv'[t-1]; S.append(pr(i2,[(0.,0.),P(1.,a0+360/n*t)+(b,),P(1.,a0+360/n*(t+1))],z-ov,z+h)); ids=ids if isinstance(ids,list) else list(ids); ids.append(i2)
            z+=h
        ids=list(ids)
        for j in range(q.choice([1,1,2])):
            i='pq'[j]; a=q.choice([0,60,90,200]); z0=q.choice([-.5,0.,.3,.5]); z1=z0+q.choice([.4,1.,2.5]); s=.4
            if q.random()<.5: S.append(pr(i,[P(1.,a),P(2.,a-20),P(2.,a+20)],z0,z1))   # an edge on the wall
            else: S.append(pr(i,[P(1.3,a-15),P(1.3,a+15),P(.3,a+30),P(.3,a-30)],z0,z1))
            ids.append(i)
        asks=U(ids,10); parts=[x for x in ids if x[0] not in 'pq']; tl=[x for x in ids if x[0] in 'pq']
        if len(parts)>1: A.append('U w '+' '.join(parts)); w='w'
        else: w=parts[0]
        for o in orders(tl,2): asks.append(f'S =S{"".join(o)} {w} {" ".join(o)}')
        scene(f'stack{k}_{m}',S,A+asks)
print('\n'.join(zn_gen.out))
