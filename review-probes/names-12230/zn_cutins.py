"""zn_cutins.py <n> <seed>: balls with holes against tools whose faces cut the ball in circles that cross no edge, so that the kernel's own cut ends on a rim"""
import sys; n=int(sys.argv[1]); seed=int(sys.argv[2]); sys.argv=['x','none']
from zn_gen import *
import zn_gen
q=random.Random(seed); u=lambda a,b,d=2:round(q.uniform(a,b),d)
P=lambda r,a:(r*math.cos(a*D),r*math.sin(a*D),0.)
UP=(0,0,-1)
def flat(i,pts,y0,y1): return f'ext {i} {fr(((0,y0,0),X,UP))} {y1-y0!r} '+' '.join(f'{a!r},{b!r},{k!r}' for a,b,k in pts)
def sec(i,a,b,y0,y1,r0=.5,r1=1.7): return flat(i,[P(r0,a),P(r1,a),P(r1,b),P(r0,b)],y0,y1)
def tri(i,a,b,R): return flat(i,[(0.,0.,0.),P(R,a),P(R,b)],-2.,2.)
def slab(i,az,el,d,h=1.2,th=1.):
    N=np.array([math.cos(el*D)*math.cos(az*D),math.sin(el*D),-math.cos(el*D)*math.sin(az*D)])
    return ext(i,N*d,N,0,th,[(-h,-h,0.),(h,-h,0.),(h,h,0.),(-h,h,0.)],Y)
for k in range(n):
    zn_gen.G=np.eye(3) if q.random()<.75 else rot((u(-1,1),1,u(-1,1)),u(0,90))
    C=q.choice([0,60,150,200,300]); S=[ball('b0',(0,0,0),1.,Y,q.choice([0,0,30]),X)]; A=[]; cur='b0'; nm=[]
    def hole(line):
        global cur
        i=f'h{len(S)}'; S.append(line(i)); nx=f'b{len(S)}'; A.append(f'S {nx} {cur} {i}'); cur=nx
    kind=q.choice(['tri','tri','slab','post','post','two'])
    d=q.choice([.95,.9,.8]); rad=math.degrees(math.acos(d)); hh=math.sin(rad*D)
    for _ in range(q.choice([1,1,2])):
        c=q.choice(['bore','bore','slot','bracket','edge','wide','xbore'])
        nm.append(c)
        if c=='bore': r=q.choice([.3,.5,.7]); hole(lambda i:rod(i,(0,0,0),Y,q.choice([0,30]),r,3.,X))
        elif c=='xbore': hole(lambda i:rod(i,(0,0,0),(math.cos((C+90)*D),0,-math.sin((C+90)*D)),0,.3,3.,Y))
        elif c=='slot': a=C+u(rad+5,300-rad,0); y=u(-.6,.5); hole(lambda i:sec(i,a,a+u(8,30,0),y,y+.15))
        elif c=='wide': y=q.choice([hh+.05,-hh-.15]); hole(lambda i:sec(i,C-50,C+45,y,y+.1,.3))
        elif c=='edge': hole(lambda i:sec(i,C-4,C+7,hh-.08,hh+.12))
        else:
            r=q.random()<.5; h=rad+5; w=q.choice([15,40])
            for a,b,y0,y1 in ((-h-4,-h,-hh-.1,hh+.1),(-h-4,w,hh+.05,hh+.1),(-h-4,w,-hh-.1,-hh-.05)): hole(lambda i:sec(i,*((C+a,C+b) if r else (C-b,C-a)),y0,y1,.4))
    if kind=='tri': W=q.choice([100,140,80]); T=[tri('t',C-W/2,C+W/2,round(d/math.cos(W/2*D),4))]
    elif kind=='slab': T=[slab('t',C,q.choice([0,0,20,-35]),d)]
    elif kind=='two': T=[slab('t0',C,0,d,.6,.5),slab('t1',C+q.choice([90,180]),0,.9,.55,.5)]; 
    else: # a post along a horizontal line through the ball, turned about it, its ends inside the ball's reach
        s=q.choice([.5,.35,.6]); L=q.choice([.6,.8,.9]); v=np.array([math.cos(C*D),0,-math.sin(C*D)]); T=[ext('t',-v*L,v,q.choice([0,20,30,45,70]),2*L,[(-s,-s,0.),(s,-s,0.),(s,s,0.),(-s,s,0.)],Y)]
    if kind=='two': A.append('U t t0 t1')
    A+=[f'S =Sbt {cur} t',f'S =Stb t {cur}',f'I =Ibt {cur} t',f'I =Itb t {cur}',f'U =Ubt {cur} t',f'U =Utb t {cur}']
    scene(f'cut{k}_{kind}_{"+".join(nm)}',S+T,A)
print('\n'.join(out))
