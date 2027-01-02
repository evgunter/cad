"""Volumes without the kernel. Pure Python."""
import math
PI=math.pi
def gl(n):
    xs=[];ws=[]
    for i in range(n):
        x=math.cos(PI*(i+0.75)/(n+0.5))
        for _ in range(100):
            p0,p1=1.0,x
            for k in range(2,n+1): p0,p1=p1,((2*k-1)*x*p1-(k-1)*p0)/k
            d=n*(x*p1-p0)/(x*x-1); dx=p1/d; x-=dx
            if abs(dx)<1e-16: break
        xs.append(x); ws.append(2/((1-x*x)*d*d))
    return xs,ws
GX,GW=gl(24)
def quad(f,a,b,parts=1):
    s=0;h=(b-a)/parts
    for p in range(parts):
        m=a+h*(p+.5)
        for x,w in zip(GX,GW): s+=w*f(m+h/2*x)
    return s*h/2
def cap(depth):           # unit ball's cap this deep
    return PI*depth*depth*(3-depth)/3
def seg(P,Q,R):           # area of triangle O P Q within the disc R, signed
    def tri(a,b): return 0.5*(a[0]*b[1]-a[1]*b[0])
    def sec(a,b): return 0.5*R*R*math.atan2(a[0]*b[1]-a[1]*b[0],a[0]*b[0]+a[1]*b[1])
    d=(Q[0]-P[0],Q[1]-P[1]); A=d[0]**2+d[1]**2
    if A==0: return 0.0
    B=P[0]*d[0]+P[1]*d[1]; C=P[0]**2+P[1]**2-R*R; D=B*B-A*C
    if D<=0: return sec(P,Q)
    s=math.sqrt(D); t1=(-B-s)/A; t2=(-B+s)/A
    if t2<=0 or t1>=1: return sec(P,Q)
    u=max(t1,0);v=min(t2,1)
    X=(P[0]+u*d[0],P[1]+u*d[1]);Y=(P[0]+v*d[0],P[1]+v*d[1])
    return (sec(P,X) if u>0 else 0)+tri(X,Y)+(sec(Y,Q) if v<1 else 0)
def dot(a,b): return sum(x*y for x,y in zip(a,b))
def cross(a,b): return (a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0])
def sc(a,k): return tuple(x*k for x in a)
def add(*v): return tuple(map(sum,zip(*v)))
def nrm(a): return math.sqrt(dot(a,a))
def unit(a): return sc(a,1/nrm(a))
def wedge(n1,d1,n2,d2):
    """unit ball and x.n1>=d1 and x.n2>=d2"""
    e=unit(cross(n1,n2)); n1,d1=unit(n1),d1/nrm(n1); n2,d2=unit(n2),d2/nrm(n2)
    u=n1; v=cross(e,u)
    m1=(1.0,0.0); m2=(dot(n2,u),dot(n2,v))
    y=(d2-d1*m2[0])/m2[1]; X=(d1,y)
    # rays along each line into the other's half plane
    r1=(0.0,1.0); r1=r1 if r1[1]*m2[1]>0 else (0.0,-1.0)
    r2=(-m2[1],m2[0]); r2=r2 if r2[0]>0 else (-r2[0],-r2[1])
    L=50.0+4*math.hypot(*X)
    A=(X[0]+L*r1[0],X[1]+L*r1[1]); B=(X[0]+L*r2[0],X[1]+L*r2[1])
    if (A[0]-X[0])*(B[1]-X[1])-(A[1]-X[1])*(B[0]-X[0])<0: A,B=B,A
    # a third far corner, down the middle of the wedge, for one nearly flat
    i=(m1[0]+m2[0],m1[1]+m2[1]); q=math.hypot(*i); M=(X[0]+L*i[0]/q,X[1]+L*i[1]/q)
    def area(R):
        return seg(X,A,R)+seg(A,M,R)+seg(M,B,R)+seg(B,X,R) if R>0 else 0.0
    # where the disc meets the apex or touches a line
    br={0.0,PI/2}
    for q in (math.hypot(*X),abs(d1),abs(d2)):
        if 0<q<1: br.add(math.acos(q))
    br=sorted(br); s=0
    for a,b in zip(br,br[1:]):
        # z = sin t, R = cos t; quadratic ends kill the roots
        m=(a+b)/2
        f=lambda t: area(math.cos(t))*math.cos(t)
        s+=quad(lambda w: f(a+w*w)*2*w,0,math.sqrt(m-a),6)+quad(lambda w: f(b-w*w)*2*w,0,math.sqrt(b-m),6)
    return 2*s
if __name__=="__main__":
    print(wedge((1,0,0),-0.0,(0,1,0),0.0)-PI/3, wedge((1,0,0),0.5,(0.3,1,0),-5)-cap(0.5), wedge((1,0,0),0.1,(0,1,0),0.2))
