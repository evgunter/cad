"""gen.py bore|two|tools|near <n>: a bored body, and a post, rod, wedge, cone or ball that touches the bore's wall while each divides the other's face"""
import sys,os; H=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,H+'/../names-12230'); WH=sys.argv[1]; N=int(sys.argv[2]); sys.argv=['x','none']
from zn_gen import *
import zn_gen
which=WH; q=random.Random({'bore':1,'two':2,'tools':3,'near':4}[WH]); R=1.
POSES=[np.eye(3),np.eye(3),rot((1,2,3),37)]
def cr(i,r,turn,a=-4.,b=4.,c=(0,0)): return rod(i,(c[0],c[1],(a+b)/2),Z,turn,r,b-a,X)
def post(i,d,w,h,roll,L=8.,off=0.,sh=0.): # along d, half width w across (in the plane of d and z), half height h
    d=np.array(d,float); d/=np.linalg.norm(d); s=np.cross(Z,d); s/=np.linalg.norm(s); u=np.cross(d,s); c,k=math.cos(roll*D),math.sin(roll*D)
    o=s*off+u*sh-d*L/2
    return ext(i,o,d,0,L,[(-w*c+h*k,-w*k-h*c,0.),(w*c+h*k,w*k-h*c,0.),(w*c-h*k,w*k+h*c,0.),(-w*c-h*k,-w*k+h*c,0.)],s)
def blk(i,t=0,s=2.,h=2.,c=(0,0)): return ext(i,(c[0],c[1],-h),Z,t,2*h,[(-s,-s,0.),(s,-s,0.),(s,s,0.),(-s,s,0.)],X)
for k in range(N):
    zn_gen.G=q.choice(POSES); az=q.choice([0,0,30,45,77]); el=q.choice([0,0,0,15,40]); d=(math.cos(az*D)*math.cos(el*D),math.sin(az*D)*math.cos(el*D),math.sin(el*D)); turn=q.choice([0,30,45,90,137,az,az+90])
    S=[];A=[];nm=''
    body=q.choice(['block','block','thin','blind','ball','rod','pipe'])
    s={'thin':1.1}.get(body,2.)
    if body in('block','thin'): S+=[blk('B',q.choice([0,0,az]),s,q.choice([2.,.8]))]
    elif body=='blind': S+=[blk('B',0,2.,2.)]
    elif body=='ball': S+=[ball('B',(0,0,0),q.choice([1.5,2.2]),q.choice([Z,X]),0,Y)]
    elif body=='rod': S+=[rod('B',(0,0,0),q.choice([Z,(1,0,0)]),20,1.8,4.4,Y)]
    else: S+=[cr('B',1.6,10,-2.,2.)]
    def tool(i,e=0.):
        t=q.choice(['post','post','post','flatpost','rod','offpost','wedge','cone','ball','half'])
        if t=='post': return t,post(i,d,R+e,q.choice([R,.5,.7]),0,sh=q.choice([0,0,.4]))
        if t=='flatpost': return t,post(i,d,R+e,.3,0,q.choice([8.,2.6,4.]),sh=q.choice([0,-.6]))
        if t=='rod': return t,rod(i,(0,0,0),d,turn,R+e,8.,Z if el==0 else (math.sin(az*D),-math.cos(az*D),0))
        if t=='offpost': w=q.choice([.4,.6]); return t,post(i,d,w,.6,0,off=q.choice([1,-1])*(R+e-w)) # one side touches from inside
        if t=='half': w=q.choice([.4,.6]); return t,post(i,d,w,.6,0,L=4.,off=q.choice([1,-1])*(R+e+w)) # touches from outside
        if t=='wedge': return t,ext(i,np.array([-4*d[0],-4*d[1],-4*d[2]]),d,0,8.,[(-R-e,-.5,0.),(R+e,-.5,0.),(R+e,.5,0.)],np.cross(Z,d))
        if t=='cone': return t,frustum(i,(0,0,-1.),Z,R+e+.25,R+e-.25,1.5,turn,X)
        return t,ball(i,(0,0,q.choice([0.,.5])),R+e,q.choice([X,Z,Y]),turn if 1 else 0,(1,1,1))
    if which in('bore','near'):
        e=q.choice([0.,1e-10,-1e-10,3e-9,-3e-9,1e-7,-1e-7,1e-4,-1e-4]) if which=='near' else 0.
        S+=[cr('h',R,turn,-1. if body=='blind' else -4.)]; t,l=tool('t',e); S.append(l); nm=f'{body}_{t}_{az}_{el}_{e}'
        A=['S b B h','S =Sbt b t','S =Stb t b','I =Ibt b t','I =Itb t b','U =Ubt b t','U =Utb t b','U =UBth B t h','U =UhtB h t B','S =S1 B h t','S =S2 B t h','S =S3 t h','S =S4 h t']
    elif which=='two':
        c=q.choice([1.2,1.6,2.4]); S=[ext('B',(-3.,-2.,-1.5),Z,0,3.,[(0.,0.,0.),(6.,0.,0.),(6.,4.,0.),(0.,4.,0.)],X),cr('h',R if c>1.2 else .6,turn,c=(-c,0)),cr('g',R if c>1.2 else .6,turn+20,c=(c,0))]; r=R if c>1.2 else .6
        t=q.choice(['post','rod','off']); S.append(post('t',X,r,q.choice([.5,r]),0,L=q.choice([8.,5.,3.])) if t=='post' else rod('t',(0,0,0),X,turn,r,8.,Y) if t=='rod' else post('t',X,.3,.5,0,off=r-.3)); nm=f'{t}_{c}'
        A=['S b B h g','S =Sbt b t','S =Stb t b','I =Ibt b t','I =Itb t b','U =Ubt b t','U =Utb t b','S =S1 B h g t','S =S2 B t g h','S =S3 B g t h']
    else:
        S+=[cr('h',R,turn)]; t,l=tool('t'); S.append(l); az2=az+q.choice([90,60]); S.append(post('u',(math.cos(az2*D),math.sin(az2*D),0),R,q.choice([.5,1.]),0,sh=q.choice([0,.9]))); nm=f'{body}_{t}_{az}'
        A=['S b B h']+[f'S =S{"".join(o)} B {" ".join(o)}' for o in itertools.permutations('htu')]+['S =Sbtu b t u','S =Sbut b u t','U =Ubtu b t u','U =Utub t u b','U =Uubt u b t']
    scene(f'{which}{k}_{nm}',S,A)
print('\n'.join(zn_gen.out))
