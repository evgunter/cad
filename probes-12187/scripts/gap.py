# deepest common point of the grown bites and the shrunk cone: convex, nested golden search
import math,sys,io,contextlib
src=open('b570.py').read().split("print('r0'")[0]
seed,i,f=int(sys.argv[1]),int(sys.argv[2]),float(sys.argv[3]); exec(src)
B=[]
for j in range(n):
    k=r.n(); side=1 if j==0 else -1
    tilt=0. if k%3==0 else r.r(-.4,.4)
    along=norm([tilt*.5,tilt,1.]) if k%2==0 else norm([tilt*.4,1.,tilt])
    root=[side*r.r(-.1,.4)*r0,r.r(.2,.7)*h,r.r(-.3,.3)*r0]
    e1=norm(cross(along,[0.,1.,0.] if k%2==0 else [0.,0.,1.])); e2=cross(along,e1)
    out=0. if side*e1[0]>0 else math.pi
    half=r.r(.4,1.3); mid=out+r.r(-.4,.4)
    d=lambda a:[e1[q]*math.cos(a)+e2[q]*math.sin(a) for q in range(3)]
    for nn in (d(mid-half+math.pi/2),d(mid+half-math.pi/2)): B.append((nn,dot(nn,root)))
t=f*r0; K=(r0-r1)/h; hy=math.hypot(K,1)
def g(x,y,z):
    m=max(c-t-(a[0]*x+a[1]*y+a[2]*z) for a,c in B)
    m=max(m,(math.hypot(x,z)-(r0-K*y))/hy+t,t-y)
    return max(m,y-(h-t)) if r1>0 else m
def mn(fn,a,b,it):
    q=.6180339887498949
    c,e=b-q*(b-a),a+q*(b-a); fc,fe=fn(c),fn(e)
    for _ in range(it):
        if fc<fe: b,e,fe=e,c,fc; c=b-q*(b-a); fc=fn(c)
        else: a,c,fc=c,e,fe; e=a+q*(b-a); fe=fn(e)
    return min(fc,fe)
R=r0
v=mn(lambda y: mn(lambda x: mn(lambda z:g(x,y,z),-R,R,38),-R,R,38),0,h,38)
print(seed,i,f,'deepest common point %.3e (negative: they overlap that deep)'%v)
