import sys,random,io,contextlib
sys.path.insert(0,'/tmp/claude-0/s/270476446790/scratchpad/designers/c')
with contextlib.redirect_stdout(io.StringIO()):
    from poly import *
P=[(0,0),(.4,0),(.5,-.9),(.6,0),(1,0),(1.5,.5),(80,8.35)]
F=mk(P);r=tuple(range(6))
print('dimple: C run 1pass',len(onepass(F,r,'ZB')[0]),'closed',len(closure(F,r)[0]))
def trim(F,rk,a,b):
    G=[];R=[]
    for (c,l),q in zip(F,rk):
        lo,hi=max(a,min(x for x,_ in c)),min(b,max(x for x,_ in c))
        if hi-lo>1e-9:
            s=[(x,z) for x,z in c if lo<x<hi]; G.append(([(lo,l[0][1]+l[1]*(lo-l[0][0]))]+s+[(hi,l[0][1]+l[1]*(hi-l[0][0]))],l));R.append(q)
    return G,R
def zat(F,x):
    for c,l in F:
        if min(p[0] for p in c)-1e-9<=x<=max(p[0] for p in c)+1e-9: return l[0][1]+l[1]*(x-l[0][0])
rnd=random.Random(11);N=20000
tot=0;ag=on=0;da=do=0;cnt={}
for _ in range(N):
    m=rnd.choice([3,4,5,6]);x=z=0;P=[(0,0)]
    for _ in range(m): x+=10**rnd.uniform(-.5,1.5);z+=rnd.choice([0,1,1])*rnd.gauss(0,1.5);P.append((x,z))
    F=mk(P);rk=list(range(m)); w=x
    a=rnd.uniform(0,w*.6);b=a+rnd.uniform(.1,.6)*(w-a)
    direct=closure(*trim(F,rk,a,b))
    big=closure(F,rk); once=trim(*big,a,b); again=closure(*once)
    tot+=1; ag+=len(direct[0])!=len(again[0]); on+=len(direct[0])!=len(once[0])
    d=lambda G:max(abs(zat(G,a+(b-a)*t/60)-zat(F,a+(b-a)*t/60)) for t in range(61))
    da=max(da,d(again[0]));do=max(do,d(once[0]))
print('profiles',tot,'| count differs from cutting before building: asked again',ag,' asked once',on,'| farthest from drawn: again %.2f once %.2f'%(da,do))
